#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: linearize_commits.sh --base <ref> [options]

Build a merge-free linear commit chain whose final tree matches --tip byte-for-byte.
This script only inspects history and writes Git commit objects; it never edits
working tree files, modifies refs, switches branches, deletes branches, or pushes.

Options:
  --base <ref>                 Base commit/branch where linearization starts (required)
  --tip <ref>                  Tip commit/branch to linearize (default: HEAD)
  --mode <first-parent|squash> Linearization strategy (default: first-parent)
  --message <text>             Commit message for --mode squash
  --message-file <path>        Commit message file for --mode squash
  --merge-meta <auto|merge>    Metadata source for merge commits in first-parent mode
                               (default: auto)
  --gpg-sign                   Sign created commits with git commit-tree -S
  --no-gpg-sign                Disable commit signing even if commit.gpgsign=true
  --dry-run                    Print planned linear commits without creating objects
  --repo <path>                Path to Git repository (default: current directory)
  -h, --help                   Show this help message
EOF
}

REPO="."
BASE_REF=""
TIP_REF="HEAD"
MODE="first-parent"
SQUASH_MSG=""
SQUASH_MSG_FILE=""
MERGE_META="auto"
GPG_SIGN="auto"
DRY_RUN=0

while [ $# -gt 0 ]; do
  case "$1" in
    --base)
      [ $# -ge 2 ] || { echo "Error: --base requires a value" >&2; exit 2; }
      BASE_REF="$2"
      shift 2
      ;;
    --tip)
      [ $# -ge 2 ] || { echo "Error: --tip requires a value" >&2; exit 2; }
      TIP_REF="$2"
      shift 2
      ;;
    --mode)
      [ $# -ge 2 ] || { echo "Error: --mode requires a value" >&2; exit 2; }
      MODE="$2"
      shift 2
      ;;
    --message)
      [ $# -ge 2 ] || { echo "Error: --message requires a value" >&2; exit 2; }
      SQUASH_MSG="$2"
      shift 2
      ;;
    --message-file)
      [ $# -ge 2 ] || { echo "Error: --message-file requires a value" >&2; exit 2; }
      SQUASH_MSG_FILE="$2"
      shift 2
      ;;
    --merge-meta)
      [ $# -ge 2 ] || { echo "Error: --merge-meta requires a value" >&2; exit 2; }
      MERGE_META="$2"
      shift 2
      ;;
    --gpg-sign)
      GPG_SIGN="true"
      shift
      ;;
    --no-gpg-sign)
      GPG_SIGN="false"
      shift
      ;;
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    --repo)
      [ $# -ge 2 ] || { echo "Error: --repo requires a value" >&2; exit 2; }
      REPO="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Error: unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

[ -n "$BASE_REF" ] || { echo "Error: --base is required" >&2; exit 2; }
case "$MODE" in
  first-parent|squash) ;;
  *) echo "Error: --mode must be 'first-parent' or 'squash'" >&2; exit 2 ;;
esac
case "$MERGE_META" in
  auto|merge) ;;
  *) echo "Error: --merge-meta must be 'auto' or 'merge'" >&2; exit 2 ;;
esac

git_cmd() {
  git -C "$REPO" "$@"
}

# Verify repository and absence of in-progress operations.
git_cmd rev-parse --git-dir >/dev/null
GIT_DIR_ABS=$(git_cmd rev-parse --absolute-git-dir)
for marker in MERGE_HEAD REBASE_HEAD CHERRY_PICK_HEAD REVERT_HEAD rebase-merge rebase-apply; do
  if [ -e "$GIT_DIR_ABS/$marker" ]; then
    echo "Error: Git operation in progress ($marker exists). Finish or abort it first." >&2
    exit 1
  fi
done

BASE_OID=$(git_cmd rev-parse --verify "${BASE_REF}^{commit}")
TIP_OID=$(git_cmd rev-parse --verify "${TIP_REF}^{commit}")
TIP_TREE=$(git_cmd rev-parse "${TIP_OID}^{tree}")

if [ "$BASE_OID" = "$TIP_OID" ]; then
  echo "Error: --base and --tip resolve to the same commit ($BASE_OID)." >&2
  exit 1
fi

if ! git_cmd merge-base --is-ancestor "$BASE_OID" "$TIP_OID"; then
  echo "Error: --base ($BASE_OID) is not an ancestor of --tip ($TIP_OID)." >&2
  exit 1
fi

if [ "$GPG_SIGN" = "auto" ]; then
  if [ "$(git_cmd config --bool --get commit.gpgsign 2>/dev/null || echo false)" = "true" ]; then
    GPG_SIGN="true"
  else
    GPG_SIGN="false"
  fi
fi

create_commit_from_refs() {
  local parent_oid="$1"
  local tree_oid="$2"
  local author_ref="$3"
  local committer_ref="$4"
  local msg_ref="$5"

  local an ae ad cn ce cd
  an=$(git_cmd show -s --format='%an' "$author_ref")
  ae=$(git_cmd show -s --format='%ae' "$author_ref")
  ad=$(git_cmd show -s --format='%aI' "$author_ref")
  cn=$(git_cmd show -s --format='%cn' "$committer_ref")
  ce=$(git_cmd show -s --format='%ce' "$committer_ref")
  cd=$(git_cmd show -s --format='%cI' "$committer_ref")

  if [ "$GPG_SIGN" = "true" ]; then
    git_cmd show -s --format='%B' "$msg_ref" | \
      GIT_AUTHOR_NAME="$an" GIT_AUTHOR_EMAIL="$ae" GIT_AUTHOR_DATE="$ad" \
      GIT_COMMITTER_NAME="$cn" GIT_COMMITTER_EMAIL="$ce" GIT_COMMITTER_DATE="$cd" \
      git_cmd commit-tree "$tree_oid" -p "$parent_oid" -S
  else
    git_cmd show -s --format='%B' "$msg_ref" | \
      GIT_AUTHOR_NAME="$an" GIT_AUTHOR_EMAIL="$ae" GIT_AUTHOR_DATE="$ad" \
      GIT_COMMITTER_NAME="$cn" GIT_COMMITTER_EMAIL="$ce" GIT_COMMITTER_DATE="$cd" \
      git_cmd commit-tree "$tree_oid" -p "$parent_oid"
  fi
}

if [ "$MODE" = "squash" ]; then
  if [ -n "$SQUASH_MSG" ] && [ -n "$SQUASH_MSG_FILE" ]; then
    echo "Error: specify only one of --message or --message-file" >&2
    exit 2
  fi
  if [ -z "$SQUASH_MSG" ] && [ -z "$SQUASH_MSG_FILE" ]; then
    echo "Error: --mode squash requires --message or --message-file" >&2
    exit 2
  fi
  if [ -n "$SQUASH_MSG_FILE" ] && [ ! -f "$SQUASH_MSG_FILE" ]; then
    echo "Error: message file not found: $SQUASH_MSG_FILE" >&2
    exit 2
  fi

  MERGES_COUNT=$(git_cmd rev-list --merges --count "${BASE_OID}..${TIP_OID}")
  TOTAL_COMMITS=$(git_cmd rev-list --count "${BASE_OID}..${TIP_OID}")
  echo "MODE=squash"
  echo "BASE_OID=$BASE_OID"
  echo "OLD_TIP=$TIP_OID"
  echo "TREE_OID=$TIP_TREE"
  echo "SOURCE_COMMITS=$TOTAL_COMMITS"
  echo "MERGES_REMOVED=$MERGES_COUNT"

  if [ "$DRY_RUN" -eq 1 ]; then
    echo "PLAN 1 SQUASH $TIP_OID -> parent $BASE_OID"
    exit 0
  fi

  if [ -n "$SQUASH_MSG_FILE" ]; then
    if [ "$GPG_SIGN" = "true" ]; then
      NEW_TIP=$(git_cmd commit-tree "$TIP_TREE" -p "$BASE_OID" -S < "$SQUASH_MSG_FILE")
    else
      NEW_TIP=$(git_cmd commit-tree "$TIP_TREE" -p "$BASE_OID" < "$SQUASH_MSG_FILE")
    fi
  else
    if [ "$GPG_SIGN" = "true" ]; then
      NEW_TIP=$(printf '%s\n' "$SQUASH_MSG" | git_cmd commit-tree "$TIP_TREE" -p "$BASE_OID" -S)
    else
      NEW_TIP=$(printf '%s\n' "$SQUASH_MSG" | git_cmd commit-tree "$TIP_TREE" -p "$BASE_OID")
    fi
  fi

  NEW_TREE=$(git_cmd rev-parse "${NEW_TIP}^{tree}")
  if [ "$NEW_TREE" != "$TIP_TREE" ] || ! git_cmd diff --quiet "$TIP_OID" "$NEW_TIP"; then
    echo "Error: tree verification failed ($NEW_TREE != $TIP_TREE)" >&2
    exit 1
  fi
  echo "NEW_TIP=$NEW_TIP"
  echo "COMMIT_COUNT=1"
  echo "TREE_VERIFIED=true"
  exit 0
fi

# first-parent mode
FIRST_PARENT_LIST=$(git_cmd rev-list --first-parent --reverse "${BASE_OID}..${TIP_OID}")
if [ -z "$FIRST_PARENT_LIST" ]; then
  echo "Error: no first-parent commits found between $BASE_OID and $TIP_OID." >&2
  exit 1
fi

# Guard against fox-trot / reversed merges where --base is only reachable via a non-first parent.
FIRST_OID=$(printf '%s\n' "$FIRST_PARENT_LIST" | head -n 1)
FIRST_PARENTS=$(git_cmd show -s --format='%P' "$FIRST_OID")
set -- $FIRST_PARENTS
if [ "${1:-}" != "$BASE_OID" ]; then
  echo "Error: --base ($BASE_OID) is not on the first-parent lineage of --tip ($TIP_OID)." >&2
  echo "Hint: a reversed/fox-trot merge likely merged base into a side branch. Inspect parents or use --mode squash." >&2
  exit 1
fi

TOTAL_MERGES=$(git_cmd rev-list --merges --count "${BASE_OID}..${TIP_OID}")
echo "MODE=first-parent"
echo "BASE_OID=$BASE_OID"
echo "OLD_TIP=$TIP_OID"
echo "TREE_OID=$TIP_TREE"
echo "MERGES_IN_RANGE=$TOTAL_MERGES"

CURRENT_PARENT="$BASE_OID"
DIVERGED=0
STEP=0
MERGES_REMOVED=0
WARNINGS=0

while IFS= read -r oid; do
  [ -n "$oid" ] || continue
  STEP=$((STEP + 1))

  parents_line=$(git_cmd show -s --format='%P' "$oid")
  set -- $parents_line
  parent_count=$#
  p1="${1:-}"
  p2="${2:-}"
  commit_tree=$(git_cmd rev-parse "${oid}^{tree}")

  if [ "$parent_count" -eq 1 ]; then
    subject=$(git_cmd show -s --format='%s' "$oid")
    if [ "$DIVERGED" -eq 0 ] && [ "$p1" = "$CURRENT_PARENT" ]; then
      echo "PLAN $STEP REUSE $oid | $subject"
      CURRENT_PARENT="$oid"
    else
      echo "PLAN $STEP REPLAY $oid | $subject"
      if [ "$DRY_RUN" -eq 0 ]; then
        CURRENT_PARENT=$(create_commit_from_refs "$CURRENT_PARENT" "$commit_tree" "$oid" "$oid" "$oid")
        echo "CREATED $STEP $CURRENT_PARENT <- $oid"
      fi
    fi
  else
    DIVERGED=1
    MERGES_REMOVED=$((MERGES_REMOVED + 1))
    meta_ref="$oid"
    note=""

    if [ "$parent_count" -eq 2 ] && [ "$MERGE_META" = "auto" ]; then
      side_count=$(git_cmd rev-list --count "${p1}..${p2}")
      side_merges=$(git_cmd rev-list --merges --count "${p1}..${p2}")
      if [ "$side_count" -eq 1 ] && [ "$side_merges" -eq 0 ]; then
        meta_ref="$p2"
        note="side-single($p2)"
      else
        WARNINGS=$((WARNINGS + 1))
        note="WARNING:multi-commit-side(commits=$side_count,merges=$side_merges)"
      fi
    elif [ "$parent_count" -gt 2 ]; then
      WARNINGS=$((WARNINGS + 1))
      note="WARNING:octopus-merge(parents=$parent_count)"
    else
      note="merge-meta($oid)"
    fi

    subject=$(git_cmd show -s --format='%s' "$meta_ref")
    echo "PLAN $STEP LINEARIZE_MERGE $oid [$note] | $subject"
    if [ "$DRY_RUN" -eq 0 ]; then
      CURRENT_PARENT=$(create_commit_from_refs "$CURRENT_PARENT" "$commit_tree" "$meta_ref" "$oid" "$meta_ref")
      echo "CREATED $STEP $CURRENT_PARENT <- $oid (meta=$meta_ref)"
    fi
  fi
done <<EOF
$FIRST_PARENT_LIST
EOF

echo "COMMIT_COUNT=$STEP"
echo "MERGES_REMOVED=$MERGES_REMOVED"
echo "WARNINGS=$WARNINGS"

if [ "$DRY_RUN" -eq 1 ]; then
  exit 0
fi

NEW_TIP="$CURRENT_PARENT"
NEW_TREE=$(git_cmd rev-parse "${NEW_TIP}^{tree}")
if [ "$NEW_TREE" != "$TIP_TREE" ] || ! git_cmd diff --quiet "$TIP_OID" "$NEW_TIP"; then
  echo "Error: tree verification failed ($NEW_TREE != $TIP_TREE)" >&2
  exit 1
fi

echo "NEW_TIP=$NEW_TIP"
if [ "$NEW_TIP" = "$TIP_OID" ]; then
  echo "ALREADY_LINEAR=true"
else
  echo "ALREADY_LINEAR=false"
fi
echo "TREE_VERIFIED=true"
