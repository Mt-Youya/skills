---
name: engineering-governance
description: Runs and interprets the read-only repo_check.py audit against the engineering-standards rules, wires it into CI as a quality gate, and manages documented exceptions via ADRs. Use when the user asks to check a repo against the standards, add a standards/structure check to CI, triage repo_check findings, decide whether a finding should be fixed or recorded as an exception, or says "规范检查", "接入 CI 门禁", "工程治理". The script never moves, deletes, renames, or edits files. Not for designing layout (use repository-structure) or fixing ecosystem manifests (use the language skills).
license: MIT
metadata:
  version: "0.1.0"
  language: "zh-CN"
  author: "Cyrus Doyle"
  suite: "engineering-standards"
---

# 工程治理：规范检查、CI 门禁与例外

## 规范位置

规范位于同级 Skill `engineering-standards-reference`（路径 `../engineering-standards-reference/`）。开始前先确认 `../engineering-standards-reference/SKILL.md` 是否存在：

- 存在：直接按需读取。
- 缺失：告诉用户缺少该 Skill，并给出安装命令（与本 Skill 装在同一个 Agent 和范围，必要时加 `-a <agent>` 或 `-g`）：
  `npx skills add Mt-Youya/skills --skill engineering-standards-reference`。**用户同意后才执行，不要静默安装。**
  用户拒绝或无法联网时，改读 <https://github.com/Mt-Youya/skills/tree/main/skills/engineering-standards/engineering-standards-reference>，并说明此次规范来自线上 main 分支，可能与已装版本不一致。
检查脚本：本 Skill 的 `scripts/repo_check.py`（只依赖 Python 3.11+ 标准库）。

## 何时使用

- 对仓库做一次规范符合性检查并解释结果；
- 把检查接入 CI，作为合并门禁；
- 对某条发现决定“修复”还是“记录为例外”；
- 定期复查（例如季度）规范偏离情况。

不适用：设计目录结构（`repository-structure`）；修改 Cargo / pnpm / Python / Java / Go 清单
（对应语言 Skill）；内容级密钥扫描、依赖漏洞扫描（使用专用工具）。

## 执行前检查

1. `python3 --version` ≥ 3.11（需要 `tomllib`）。低于该版本时 TOML 清单不会被解析，脚本仍可运行但结果不完整，需告知用户。
2. 确认检查根目录；了解仓库中哪些目录是示例或测试夹具，必要时用 `--exclude` 排除。
3. 读取仓库已有的 ADR（`docs/adr/`），已记录的例外不重复报告为待修复项。

## 流程

1. **运行检查**（只读）：

   ```bash
   python3 <skill-dir>/scripts/repo_check.py <root>
   python3 <skill-dir>/scripts/repo_check.py <root> --format json
   ```

2. **解读结果**：按 [发现代码说明](references/finding-codes.md) 逐条解释，给出对应规范链接（`rule` 字段）。
   级别含义：`error` 对应 MUST，`warning` 对应 SHOULD，`info` 对应 MAY 或提示。
3. **分类处理**：
   - 误报（例如夹具目录被扫描）：用 `--exclude` 排除，并在 CI 命令中固定；
   - 需修复：转交对应 Skill（结构问题 → `repository-structure`，生态问题 → 语言 Skill），本 Skill 不直接改清单；
   - 有意偏离：按 [例外与 ADR](../engineering-standards-reference/general/exceptions-and-adr.md) 写 ADR，经用户确认后提交。
4. **接入 CI**（用户同意后）：参考 [CI 接入示例](references/ci-integration.md)，先以 `--fail-on error` 上线，
   稳定后再考虑提升到 `warning`。
5. **报告**：输出摘要、需修复项、建议的例外、CI 改动。

## 需读取的 references

- 必读：[发现代码说明](references/finding-codes.md)、[通用规范索引](../engineering-standards-reference/general/README.md)。
- 接入 CI 时：[CI 接入示例](references/ci-integration.md)、[CI 与质量门禁](../engineering-standards-reference/general/ci-quality-gates.md)。
- 处理例外时：[例外与 ADR](../engineering-standards-reference/general/exceptions-and-adr.md)。

## 修改范围

- 允许：运行 `repo_check.py`；经用户同意后新增 CI 工作流步骤、新增 ADR 文件。
- 禁止：为消除发现而移动、删除、重命名文件或修改清单（交给对应 Skill）；把 `--fail-on` 设为
  `warning` 以上而未经用户确认；修改脚本以隐藏发现；在报告中输出疑似密钥文件的内容。

## 验证

```bash
python3 <skill-dir>/scripts/repo_check.py <root> --fail-on error; echo "exit=$?"
python3 <skill-dir>/scripts/test_repo_check.py
```

退出码：`0` 通过，`1` 存在达到 `--fail-on` 级别的发现，`2` 参数或运行错误。

## 输出格式

```markdown
## 规范检查：<repo>

**形态**：… **摘要**：error N / warning N / info N

| 级别 | 代码 | 路径 | 说明 | 处理建议 |
| ---- | ---- | ---- | ---- | -------- |

**转交**：<Skill → 发现代码>
**建议记录为例外**：<发现 → ADR 标题>
**CI**：未接入 / 已接入（命令：…）
```

## 歧义与高风险

- 规范与仓库既有约定冲突：以既有约定为准，建议写 ADR，不判定为违规。
- `secret-file-tracked`：只报告路径，提示用户轮换密钥并从历史中清除；不打开文件，不自行改写历史。
- 发现数量很多时：先给出按代码聚合的统计，再询问优先处理哪类。
- 脚本结论与人工判断不一致时，以人工核实为准，并在报告中说明脚本的局限。
