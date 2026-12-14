# Transcript formats (field level)

SKILL.md covers _how to use_ the tooling; this file covers _what the formats look like_, for when a parser needs writing or debugging.

## Contents

- [Platform path conventions](#platform-path-conventions)
- [Path slug encodings](#path-slug-encodings)
- [DSH](#dsh)
- [Claude Code](#claude-code)
- [Codex](#codex)
- [MAgent](#magent)
- [Antigravity CLI (agy)](#antigravity-cli-agy)
- [Cursor](#cursor)
- [Grok Build](#grok-build)
- [Pi](#pi)
- [Hermes](#hermes)
- [Cline](#cline)
- [VS Code family](#vs-code-family)
- [Other sources and external tooling boundaries](#other-sources-and-external-tooling-boundaries)
- [Ownership resolution order](#ownership-resolution-order)

---

## Platform path conventions

Command-line tools keep sessions in `~/` dot-directories, identical on every platform. GUI clients move theirs around, so those locations **must be probed, never hard-coded**.

| Purpose         | Windows                           | macOS                                         | Linux                                |
| --------------- | --------------------------------- | --------------------------------------------- | ------------------------------------ |
| Home            | `%USERPROFILE%`                   | `/Users/<name>`                               | `/home/<name>`                       |
| App config/data | `%APPDATA%` (Roaming)             | `~/Library/Application Support`               | `$XDG_CONFIG_HOME` or `~/.config`    |
| Local data      | `%LOCALAPPDATA%`                  | `~/Library/Application Support`               | `$XDG_DATA_HOME` or `~/.local/share` |
| CLI dot-dirs    | `~/.claude`, `~/.codex`, `~/.dsh` | same                                          | same                                 |
| VS Code family  | `%APPDATA%/Code/User/...`         | `~/Library/Application Support/Code/User/...` | `~/.config/Code/User/...`            |

The Rust CLI probes `%APPDATA%`, `$XDG_CONFIG_HOME`/`~/.config`, and macOS Application Support. An explicit `SESSION_ARCHAEOLOGY_HOME` isolates fixture stores and suppresses host APPDATA/XDG paths. The table describes platform conventions, not proof that every product/platform format has been tested.

Normalize both path separators and existing local path aliases before ownership checks. In particular, macOS `/var` and `/private/var` can name the same directory. Preserve foreign Windows drive paths when inspecting copied records on another OS; never infer ownership from a slug.

---

## Path slug encodings

For a given project path, each tool encodes a different directory name. The rules differ and **neither is reversible**:

| Tool        | Input path       | Encoded as        | Rule                                    |
| ----------- | ---------------- | ----------------- | --------------------------------------- |
| Claude Code | `C:\work\demo`   | `C--work-demo`    | `:` → `-`, `\` → `-` (no collapsing)    |
| DSH         | `C:\work\demo`   | `--C-work-demo--` | `:` dropped, `\` → `-`, wrapped in `--` |
| Claude Code | `/home/dev/demo` | `-home-dev-demo`  | `/` → `-` as well                       |

Because a path can itself contain `-`, decoding is ambiguous. **Never reconstruct a project path from a slug.**

---

## DSH

### Layout

```
~/.dsh/sessions/<slug>/<session-dir>/session.v<N>.jsonl.zstd
~/.dsh/storages/workspace.json          # authoritative registry
```

A session directory may hold both `session.v3` and `session.v4`. Historical samples showed **v4 = v3 plus one `session/end-seed` record**, identical otherwise; verify actual files rather than assuming every version pair has that relationship. Take the highest version.

### Multi-frame zstd (the easiest trap to fall into)

The file is **several independent zstd frames concatenated**, one written per append:

- Historical observations: `zlib.zstdDecompressSync(wholeFile)` returned only the first frame (a 208–283-byte session header) without errors; streaming showed the same behavior.
- Earlier records report 58 frames in a 103 KB sample and 5582 in an 8.3 MB sample. The implementation review did not retest those samples or every Node version. Do not treat historical observations as guarantees for the current runtime.

The bundled Rust CLI uses the zstd library's streaming decoder across concatenated frames. It never scans compressed bytes for frame magic or invokes an external decoder. Interrupted/corrupt decoding is reported in diagnostics and makes the inventory incomplete. A bounded page does not verify decompression to EOF. Record original byte/line counts and tail events, then reconcile against the registry before judging coverage.

### Event types

Known samples begin with `{"type":"session", "version":N, "id":"...", "cwd":"...", "createdAt":<ms>}`.

| `type`                                 | Key fields                                         | Use                                            |
| -------------------------------------- | -------------------------------------------------- | ---------------------------------------------- |
| `session`                              | `id`, `cwd`, `createdAt`, `agentPreset`            | **ownership signal**, session metadata         |
| `user/message`                         | `data.content[]` (block array), `data.role`        | user input                                     |
| `assistant/message`                    | `data.message.content[]`, `data.turn`, `data.step` | assistant output (includes `reasoning` blocks) |
| `tool/call`                            | `data.name`, `data.arguments` (JSON string)        | tool invocation                                |
| `tool/result`                          | `data.message.content[].text`, `data.toolCallId`   | tool result                                    |
| `session/title`                        | `data.title`                                       | session title                                  |
| `compaction/summary`                   | `data.summary`                                     | context-compaction summary                     |
| `turn/start`, `step/start`, `step/end` | `data.turn`, `data.step`                           | turn boundaries                                |
| `session/end-seed`                     | —                                                  | new in v4, session end marker                  |

Timestamps: top-level `time` (ms epoch); the `session` line uses `createdAt`.

---

## Claude Code

### Layout

```
~/.claude/projects/<slug>/<uuid>.jsonl
~/.claude/history.jsonl                 # global prompt history, carries `project`
```

### Line types

| `type`                                                       | Notes                                                                                            |
| ------------------------------------------------------------ | ------------------------------------------------------------------------------------------------ |
| `user` / `assistant`                                         | the conversation; `message.content` is a string or a block array, **every record carries `cwd`** |
| `mode`, `permission-mode`                                    | session mode                                                                                     |
| `file-history-snapshot`, `file-history-delta`                | file snapshots                                                                                   |
| `attachment`                                                 | attachments                                                                                      |
| `system`                                                     | system events                                                                                    |
| `ai-title`                                                   | session title                                                                                    |
| `cost-state`, `queue-operation`, `last-prompt`, `atis-latch` | metadata                                                                                         |

### Content block types

`text` (body), `tool_use` (`name`/`input`), `tool_result` (`content`), `thinking`.

Tool results appear as `tool_result` blocks inside **`user` records** — do not treat them as user input.

---

## Codex

### Layout

```
~/.codex/sessions/YYYY/MM/DD/rollout-<ISO time>-<uuid>.jsonl
~/.codex/sessions/YYYY/MM/DD/rollout-<ISO time>-<uuid>.jsonl.zst
```

### Line types

The first line is `type=session_meta`; `payload.cwd` is the **ownership signal** and `payload.id` is the session id.

| `type`                                                           | Notes                                                                                                         |
| ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `session_meta`                                                   | first line: cwd, id, cli_version, base_instructions                                                           |
| `response_item`                                                  | `payload.type=message`, `payload.role` in developer/user/assistant, `content[]` of `input_text`/`output_text` |
| `event_msg`                                                      | `payload.type` such as `task_started`, `item_completed` (`item.type` = `UserMessage`/`AgentMessage`)          |
| `turn_context`, `world_state`, `token_usage_record`, `compacted` | metadata                                                                                                      |

`event_msg.item_completed` and `response_item` may duplicate the same message, but the latter also contains `function_call` and `function_call_output`. Full review must retain actual tool arguments and results, not just extract messages. When omitting repeatedly injected system/developer prompts, record their types as well.

---

## MAgent

### Layout

```
~/.magent/sessions/<percent-encoded-cwd>/<session-id>/
  summary.json
  chat_history.jsonl
  updates.jsonl
  recap_requests/*.json
  terminal/*.log
```

`summary.json` supplies `info.id` (fallback: directory name), `info.cwd` or `git_root_dir` for
**ownership**, `generated_title`/`session_summary`, and `created_at`/`updated_at`. The encoded
directory name is never ownership proof. A session is one directory: `updates.jsonl`,
`recap_requests`, terminal logs and `subagents/` artifacts belong to it and are not separate
sessions.

### Message rows

`chat_history.jsonl` rows:

| `type`        | Key fields                                                                    | Use                                                    |
| ------------- | ----------------------------------------------------------------------------- | ------------------------------------------------------ |
| `system`      | `content`                                                                     | injected system prompt; not conversation               |
| `user`        | `content[]` text blocks; `synthetic_reason` marks injected context            | user input                                             |
| `assistant`   | `content`; `tool_calls[]` with `id`, `name`, `arguments` (JSON string)        | assistant output and tool calls                        |
| `reasoning`   | `summary[]`, `encrypted_content`                                              | reasoning; not user/assistant conversation             |
| `tool_result` | `tool_call_id`, `content`, `is_error`; may hold `[Tool result omitted — too old]` | tool result                                            |

### Omitted results

`updates.jsonl` rows carry `params.update`; `sessionUpdate=tool_call_update` has `toolCallId`,
`status`, and sometimes `content` text blocks or `rawOutput` (for example ListDir, SearchReplace,
Todo, TaskOutput). The CLI matches `toolCallId` to an omitted `tool_result`, replaces the marker
when the retained update has extractable text, and notes the recovery. Message line numbers
remain `chat_history.jsonl` line numbers. Otherwise inspect the matching `recap_requests` snapshot
or `terminal/<id>.log` manually and keep the gap explicit.

---

## Antigravity CLI (agy)

### Layout

```
~/.gemini/antigravity-cli/
  brain/<conversation-id>/.system_generated/logs/transcript_full.jsonl
  brain/<conversation-id>/.system_generated/logs/transcript.jsonl
  conversation_summaries.db
  cache/conversation_metadata.json
  history.jsonl
```

The CLI reads `transcript_full.jsonl` as the original file, falling back to `transcript.jsonl`
only when the full file is absent (its tool argument values are double-encoded). Ownership comes
from `conversation_summaries.workspace_uris` (a JSON array of `file://` URIs, decoded before the
cwd check), with `cache/conversation_metadata.json` (`conversations[id].summary.WorkspaceURIs`)
and `history.jsonl` (`conversationId`, `workspace`) as metadata fallbacks. The summary's `title`
is used when nonempty; otherwise its `preview` becomes the title. Encoded paths are never proof
of ownership.

`conversations/<conversation-id>.db` is the canonical resume store, but its
`steps.step_payload` blobs are protobuf. The CLI does not decode them; it covers only the
readable transcript, so steps omitted from that file are gaps rather than recovered history.
`transcript_full.jsonl` needs no SQLite access for step parsing; SQLite is read through the
bundled library for summary/ownership metadata.

### Step rows

`transcript_full.jsonl` rows carry `step_index`, `source`, `type`, `status`, `created_at`,
`content`, optional `thinking`, and optional `tool_calls[]`.

| `type` | CLI handling |
| --- | --- |
| `USER_INPUT` | user message; text is extracted from `<USER_REQUEST>…</USER_REQUEST>`, dropping `<ADDITIONAL_METADATA>` / `<USER_SETTINGS_CHANGE>` wrappers |
| `PLANNER_RESPONSE` | assistant `content` plus each `tool_calls[]` entry (`name`, `args`) as a tool call |
| `SYSTEM_MESSAGE`, `CHECKPOINT` | system message |
| `CONVERSATION_HISTORY` | empty placeholder; skipped |
| other `source=MODEL` result steps (`RUN_COMMAND`, `VIEW_FILE`, `CODE_ACTION`, `GREP_SEARCH`, `LIST_DIRECTORY`, etc.) | tool result message |

`thinking` is not emitted (it is reasoning, not assistant-visible conversation). The file order is
the step order; gaps in `step_index` are normal and do not by themselves mean lost data.

---

## Cursor

`~/.cursor/chats/<md5(workspace-path)>/<agent-id>/store.db` is a SQLite store with
`meta(key, value)` and `blobs(id, data)`. `meta.value` at key `0` is hex-encoded JSON
(`agentId`, `createdAt` in milliseconds, `name`, `lastUsedModel`, optional `currentPlanUri`).
`blobs.data` is JSON when it carries `role` plus `content` (string or `text` / `tool-call`
items) and otherwise includes opaque protobuf state. The CLI orders messages by blobs `rowid`
and uses `blobs.rowid` as their coordinate; it does not decode the ordering DAG and does not
claim chronological precision. Ownership is resolved from `currentPlanUri`, then by matching
an ancestor path found in a blob against the MD5 workspace directory name, then from the
`Workspace Path:` literal in a `<user_info>` message. Cursor IDE
`workspaceStorage/chatSessions` remains covered separately by the VS Code-family adapter.

## Grok Build

`~/.grok/sessions/<encoded-cwd>/<session-id>/` contains `summary.json`, `chat_history.jsonl`
and `updates.jsonl`; the CLI uses `info.id` / `info.cwd`, title, and created/updated timestamps
from `summary.json`. In `chat_history.jsonl`, a human `user` record has `prompt_index` and no
`synthetic_reason`; its `<user_query>…</user_query>` text is extracted. `assistant` has a
string `content` and optional `tool_calls[]` (`id`, `name`, JSON-string `arguments`);
`tool_result` is a string keyed by `tool_call_id`; `backend_tool_call` has `kind.tool_type`;
`reasoning` and `system` are skipped. Chat records carry no timestamps. `updates.jsonl` is
usage/cost ledgers, not conversation.

## Pi

`~/.pi/agent/sessions/<encoded-project>/<timestamp>_<session-id>.jsonl`. The first row is
`{"type":"session","version":N,"id":"…","timestamp":"…","cwd":"…"}`. `type:"message"` rows
carry `message.role` (`user`, `assistant`, `toolResult`, …); assistant `content` is a block
array with `text`, `thinking`, and `toolCall` (`id`, `name`, `arguments`). A `session_info`
row can supply `name` as the title. The CLI emits messages in file order and does not narrow
a branching `id`/`parentId` session tree to the current leaf.

## Hermes

`~/.hermes/state.db` has `sessions` (`id`, `cwd`/`git_repo_root`, `title`, `started_at`,
`ended_at`, …) and `messages` (`session_id`, `role`, `content`, `tool_calls`, `tool_call_id`,
`tool_name`, `timestamp`). Content may be plain text or JSON; `tool_calls` is OpenAI-style
(`function.name`, `function.arguments`). SQLite message coordinates are `messages.id` values.
Legacy surfaces under `~/.hermes/sessions/` are `<id>.jsonl` transcripts or `session_<id>.json`
snapshots with `{session_id, session_start, last_updated, messages[]}`; nested `saved/` data
and `sessions.json` are skipped. When the same id exists in both surfaces the CLI keeps the
one with more messages. Hermes sessions without a recorded cwd need explicit `--content`.

## Cline

Cline v4: `~/.cline/data/sessions/<id>/<id>.messages.json` with
`{version, sessionId, agent, updated_at, messages[]}`; the sidecar `<id>.json` manifest or
`~/.cline/data/db/sessions.db` supplies `cwd`, title, and timestamps. Messages have
`role: user|assistant` and `content` blocks `text` / `tool_use` / `tool_result` / `thinking`.
Pre-v4 tasks live under a VS Code-family product's
`User/globalStorage/saoudrizwan.claude-dev/tasks/<taskId>/api_conversation_history.json` (an
Anthropic-style message array); `state/taskHistory.json` supplies
`cwdOnTaskInitialization` and the task title. Cline message coordinates are `messages[]`
indexes. A product's `ui_messages.json` is not used as the conversation source.

---

## VS Code family

The Rust CLI enumerates `workspaceStorage/chatSessions/*.jsonl` for Code, Code - Insiders, VSCodium, Cursor, Windsurf, and Trae, parsing only the patch layout below. This does not cover every product's entire chat storage. CatPaw IDE is absent from the CLI's supported product list; native Cursor Agent, other extensions, databases, and remote stores must not be considered supported on that basis.

### Layout

```
%APPDATA%/<product>/User/workspaceStorage/<hash>/workspace.json
%APPDATA%/<product>/User/workspaceStorage/<hash>/chatSessions/<uuid>.jsonl
```

`workspace.json`'s `folder` looks like `file:///c%3A/work/demo` and needs URL-decoding.

### Patch stream

Each line is one JSON object:

- `{"kind":0,"v":{...}}` — the initial full object (`v.requests[]` is the conversation)
- `{"kind":1,"k":[path...],"v":value}` — patch by path
- any other `kind` — treat as unknown and skip

**Many sessions have an empty `requests` array** — the file exists but holds no conversation. Always filter on "message count > 0".

---

## Other sources and external tooling boundaries

These are historical locations for manually locating authorized originals. The bundled Rust CLI reports these tools as unsupported; it does not contain the formerly documented external accelerator or adapters for them. Confirm actual metadata and format versions before reading.

| Source  | Historical file-location clues                                                                                                         | Ownership and review notes                                                                                                                                                                 |
| ------- | --------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| CatPaw  | `transcript.txt` or `agent-transcripts/*.jsonl` under `~/.catpaw/projects` and `~/.catpaw/sessions`; application-root `CatPaw IDE/User/workspaceStorage` | Encoded directories are discovery clues only; confirm ownership with actual cwd/workspace URI and the user's task. List unrecognized formats separately and do not claim full coverage     |
| CatDesk | `.jsonl`/`.log`/`.json` under `~/.catdesk/sessions`, `~/.catdesk/logs/conversations`, and `~/.catdesk/logs/saved_sessions`            | Accepting files under these rules does not mean every payload becomes a complete conversation. Confirm against actual metadata/content and deduplicate logs and saved copies               |

The implemented sources are `claude-code`, `dsh`, `codex`, `magent`, `agy`, `copilot`, `cursor`,
`grok-build`, `pi`, `hermes`, and `cline`. Doctor reports
separate unsupported probes for CatPaw and CatDesk; their absence from a probe or from a scan does
not establish that they have no sessions. Read manually supplied originals only within scope.

### Original evidence and paging coordinates

- `sessions export --full` retains recognized Claude tool inputs/results, Codex function calls and
  outputs, and DSH arguments/results. It does not truncate DSH results, but cannot recover omitted
  history, unknown event fields, attachment pixels or encrypted reasoning. Verify against originals.
- `read --file FILE --from 1 --to 200` does not run discovery. `lines[].line` uses positive,
  inclusive original text line numbers; the next page begins at 201, not displayed message 201.
- Plain UTF-8 text, JSONL and `.zst`/`.zstd` text are read as numbered raw lines. Compressed line
  numbers refer to decompressed text. Credential values are redacted, but injected context,
  duplicate mirrors, inline images and JSON-encoded tool strings are not semantically rewritten.
- VS Code messages reconstructed from patches have line 0 and an explicit derived-data note.
  Page the original patch stream to establish the actual source ranges; never cite line 0 as a
  historical transcript coordinate.
- Invalid JSON lines and read/decode failures are reported separately. An incomplete scan/export
  returns available data with exit 1. EOF parsing is never completed semantic review.


## Ownership resolution order

1. **`cwd` recorded inside the session** (DSH first line / every Claude message / Codex `session_meta` / Copilot `workspace.json`) — highest authority, and match by **prefix**, not equality, because a session may have started in a subdirectory of it.
2. **The tool's own registry** (`~/.dsh/storages/workspace.json`, `tables.workspaces[*].sessionIds`) — for reconciliation and fallback.
3. **Content matching** — last resort only, and **both separators must be tried**: `norm()` produces forward slashes while transcripts quote backslashes.

DSH session IDs may appear with or without a `session-` prefix; normalize that prefix only inside DSH registry comparisons, never across different tools.
