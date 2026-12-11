"""repo_check 的扫描层：遍历目录、识别清单文件、解析 workspace 声明、判定仓库形态。

只读：本模块只读取文件，并调用只读的 `git ls-files`。不移动、删除、重命名或修改任何文件。
"""

from __future__ import annotations

import fnmatch
import glob
import json
import os
import posixpath
import re
import subprocess
import xml.etree.ElementTree as ET
from dataclasses import asdict, dataclass, field
from pathlib import Path

try:
    import tomllib
except ModuleNotFoundError:  # pragma: no cover - Python < 3.11
    tomllib = None

LEVELS = ("error", "warning", "info")
LEVEL_RANK = {name: i for i, name in enumerate(LEVELS)}

# 构建产物、依赖目录：不进入扫描
SKIP_DIRS = frozenset(
    {"node_modules", "target", "build", "dist", "out", "vendor", "venv", "__pycache__", "bin", "obj"}
)
# 测试夹具目录：其中的清单文件不是真实项目
FIXTURE_DIRS = frozenset({"fixtures", "__fixtures__", "testdata", "test-fixtures"})

MANIFESTS = {
    "Cargo.toml": "rust",
    "package.json": "js",
    "pyproject.toml": "python",
    "setup.py": "python",
    "pom.xml": "java",
    "build.gradle": "java",
    "build.gradle.kts": "java",
    "settings.gradle": "java",
    "settings.gradle.kts": "java",
    "go.mod": "go",
}

# 各 workspace 工具认定“成员目录”所需的清单文件
MEMBER_MANIFESTS = {
    "cargo": ("Cargo.toml",),
    "pnpm": ("package.json",),
    "npm": ("package.json",),
    "uv": ("pyproject.toml",),
    "maven": ("pom.xml",),
    "gradle": ("build.gradle", "build.gradle.kts"),
    "go-work": ("go.mod",),
}


@dataclass
class Finding:
    level: str
    code: str
    message: str
    path: str = "."
    rule: str | None = None


@dataclass
class Project:
    path: str
    ecosystem: str
    manifests: list[str] = field(default_factory=list)
    name: str | None = None
    workspace: str | None = None  # 所属 workspace 根；独立项目或顶层根为 None
    data: dict = field(default_factory=dict, repr=False)

    def to_dict(self) -> dict:
        return {
            "path": self.path,
            "ecosystem": self.ecosystem,
            "manifests": self.manifests,
            "name": self.name,
            "workspace": self.workspace,
        }


@dataclass
class Workspace:
    tool: str
    ecosystem: str
    root: str
    declared: list[str]
    excluded: list[str] = field(default_factory=list)
    members: list[str] = field(default_factory=list)
    missing: list[str] = field(default_factory=list)  # 未匹配到任何目录的声明
    no_manifest: list[str] = field(default_factory=list)  # 匹配到但缺少清单的目录
    undeclared: list[str] = field(default_factory=list)  # 有清单但未被声明的目录

    def to_dict(self) -> dict:
        return asdict(self)


def join(base: str, sub: str) -> str:
    if base == ".":
        return posixpath.normpath(sub)
    return posixpath.normpath(f"{base}/{sub}")


def under(path: str, base: str) -> bool:
    return base == "." or path == base or path.startswith(base + "/")


def depth(path: str) -> int:
    return 0 if path == "." else path.count("/") + 1


class Scan:
    def __init__(self, root: str | Path, excludes: list[str] | tuple[str, ...] = ()):
        self.root = Path(root).resolve()
        self.excludes = [e.strip().strip("/") for e in excludes if e.strip()]
        self.files: dict[str, list[str]] = {}
        self.parse_errors: list[tuple[str, str]] = []
        self._walk()
        self.projects: dict[tuple[str, str], Project] = {}
        self._detect_projects()
        self.workspaces: list[Workspace] = []
        self._detect_workspaces()
        self._assign_members()
        self.tracked = git_ls_files(self.root)

    # ---- 路径工具 ----
    def rel(self, p: Path | str) -> str:
        r = os.path.relpath(p, self.root).replace(os.sep, "/")
        return "." if r == "." else r

    def abs(self, rel: str) -> Path:
        return self.root if rel == "." else self.root / rel

    def is_skipped(self, rel: str) -> bool:
        if rel == ".":
            return False
        parts = rel.split("/")
        for part in parts:
            if part in SKIP_DIRS or part in FIXTURE_DIRS or part.startswith("."):
                return True
        prefixes = ["/".join(parts[: i + 1]) for i in range(len(parts))]
        return any(fnmatch.fnmatch(p, pat) for p in prefixes for pat in self.excludes)

    def files_in(self, rel: str) -> list[str]:
        if rel in self.files:
            return self.files[rel]
        d = self.abs(rel)
        if not d.is_dir():
            return []
        return sorted(f.name for f in d.iterdir() if f.is_file())

    def has(self, rel: str, name: str) -> bool:
        return name in self.files_in(rel)

    def read_text(self, rel_file: str) -> str | None:
        try:
            return self.abs(rel_file).read_text(encoding="utf-8", errors="replace")
        except OSError:
            return None

    def load_toml(self, rel_file: str) -> dict:
        text = self.read_text(rel_file)
        if text is None or tomllib is None:
            return {}
        try:
            return tomllib.loads(text)
        except tomllib.TOMLDecodeError as exc:
            self.parse_errors.append((rel_file, str(exc)))
            return {}

    def load_json(self, rel_file: str) -> dict:
        text = self.read_text(rel_file)
        if text is None:
            return {}
        try:
            data = json.loads(text)
        except json.JSONDecodeError as exc:
            self.parse_errors.append((rel_file, str(exc)))
            return {}
        return data if isinstance(data, dict) else {}

    def expand(self, base: str, pattern: str) -> list[str]:
        """按 glob 展开相对 base 的模式，只返回未被跳过、位于根内的目录。"""
        pat = pattern.strip().rstrip("/")
        if pat.startswith("./"):
            pat = pat[2:]
        if pat in ("", "."):
            return [base]
        full = os.path.join(glob.escape(str(self.abs(base))), pat)
        out = set()
        for hit in glob.glob(full, recursive=True):
            if not os.path.isdir(hit):
                continue
            rel = self.rel(hit)
            if rel.startswith("..") or self.is_skipped(rel):
                continue
            out.add(rel)
        return sorted(out)

    # ---- 扫描 ----
    def _walk(self) -> None:
        for dirpath, dirnames, filenames in os.walk(self.root):
            rel = self.rel(dirpath)
            dirnames[:] = sorted(d for d in dirnames if not self.is_skipped(join(rel, d)))
            self.files[rel] = sorted(filenames)

    def all_files(self) -> list[str]:
        return [join(d, f) for d, names in self.files.items() for f in names]

    def _detect_projects(self) -> None:
        for d, names in self.files.items():
            for fname in names:
                eco = MANIFESTS.get(fname)
                if eco is None:
                    continue
                proj = self.projects.setdefault((d, eco), Project(d, eco))
                proj.manifests.append(fname)
        for proj in self.projects.values():
            self._load(proj)

    def _load(self, proj: Project) -> None:
        d = proj.path
        if proj.ecosystem == "rust":
            proj.data = self.load_toml(join(d, "Cargo.toml"))
            proj.name = _get(proj.data, "package", "name")
        elif proj.ecosystem == "js":
            proj.data = self.load_json(join(d, "package.json"))
            proj.name = proj.data.get("name") if isinstance(proj.data.get("name"), str) else None
        elif proj.ecosystem == "python":
            if "pyproject.toml" in proj.manifests:
                proj.data = self.load_toml(join(d, "pyproject.toml"))
            proj.name = _get(proj.data, "project", "name") or _get(proj.data, "tool", "poetry", "name")
        elif proj.ecosystem == "java":
            if "pom.xml" in proj.manifests:
                proj.data["pom"] = self._parse_pom(join(d, "pom.xml"))
                proj.name = proj.data["pom"].get("artifactId")
            for settings in ("settings.gradle.kts", "settings.gradle"):
                if settings in proj.manifests:
                    text = self.read_text(join(d, settings)) or ""
                    proj.data["gradle_includes"] = parse_gradle_includes(text)
                    m = re.search(r"rootProject\.name\s*=\s*[\"']([^\"']+)", text)
                    proj.name = proj.name or (m.group(1) if m else None)
                    break
        elif proj.ecosystem == "go":
            text = self.read_text(join(d, "go.mod")) or ""
            m = re.search(r"^\s*module\s+(\S+)", text, re.M)
            proj.name = m.group(1).strip('"') if m else None
            proj.data = {
                "module": proj.name,
                "go": bool(re.search(r"^\s*go\s+\d", text, re.M)),
                "has_require": bool(re.search(r"^\s*require\b", text, re.M)),
            }

    def _parse_pom(self, rel_file: str) -> dict:
        try:
            root = ET.parse(self.abs(rel_file)).getroot()
        except (ET.ParseError, OSError) as exc:
            self.parse_errors.append((rel_file, str(exc)))
            return {}

        def local(tag: str) -> str:
            return tag.rsplit("}", 1)[-1]

        info: dict = {"modules": []}
        for child in root:
            name = local(child.tag)
            if name in ("artifactId", "packaging") and child.text:
                info[name] = child.text.strip()
            elif name == "modules":
                info["modules"] = [
                    (m.text or "").strip() for m in child if local(m.tag) == "module" and m.text
                ]
        return info

    def _detect_workspaces(self) -> None:
        for d, names in self.files.items():
            if "pnpm-workspace.yaml" in names:
                text = self.read_text(join(d, "pnpm-workspace.yaml")) or ""
                pats = parse_pnpm_packages(text)
                inc = [p for p in pats if not p.startswith("!")]
                exc = [p[1:] for p in pats if p.startswith("!")]
                self.workspaces.append(Workspace("pnpm", "js", d, inc, exc))
            if "go.work" in names:
                uses = parse_go_work(self.read_text(join(d, "go.work")) or "")
                self.workspaces.append(Workspace("go-work", "go", d, uses))
        for proj in self.projects.values():
            data, d = proj.data, proj.path
            if proj.ecosystem == "rust" and isinstance(data.get("workspace"), dict):
                ws = data["workspace"]
                self.workspaces.append(
                    Workspace("cargo", "rust", d, list(ws.get("members", [])), list(ws.get("exclude", [])))
                )
            elif proj.ecosystem == "js" and "workspaces" in data and not self.has(d, "pnpm-workspace.yaml"):
                pats = data["workspaces"]
                if isinstance(pats, dict):
                    pats = pats.get("packages", [])
                if isinstance(pats, list):
                    self.workspaces.append(Workspace("npm", "js", d, [str(p) for p in pats]))
            elif proj.ecosystem == "python":
                uvws = _get(data, "tool", "uv", "workspace")
                if isinstance(uvws, dict):
                    self.workspaces.append(
                        Workspace("uv", "python", d, list(uvws.get("members", [])), list(uvws.get("exclude", [])))
                    )
            elif proj.ecosystem == "java":
                mods = data.get("pom", {}).get("modules") or []
                if mods:
                    mods = [posixpath.dirname(m) if m.endswith(".xml") else m for m in mods]
                    self.workspaces.append(Workspace("maven", "java", d, mods))
                incs = data.get("gradle_includes") or []
                if incs:
                    self.workspaces.append(Workspace("gradle", "java", d, incs))
        for ws in self.workspaces:
            self._resolve(ws)
        self._find_undeclared()

    def _excluded(self, ws: Workspace, path: str) -> bool:
        for pat in ws.excluded:
            target = join(ws.root, pat.rstrip("/"))
            if under(path, target) or fnmatch.fnmatch(path, target):
                return True
        return False

    def _resolve(self, ws: Workspace) -> None:
        manifests = MEMBER_MANIFESTS[ws.tool]
        members: set[str] = set()
        for pat in ws.declared:
            hits = [h for h in self.expand(ws.root, pat) if not self._excluded(ws, h)]
            if not hits:
                ws.missing.append(pat)
                continue
            for hit in hits:
                if any(self.has(hit, m) for m in manifests):
                    members.add(hit)
                elif hit != ws.root:
                    ws.no_manifest.append(hit)
        members.discard(ws.root)
        ws.members = sorted(members)
        ws.no_manifest = sorted(set(ws.no_manifest))

    def _find_undeclared(self) -> None:
        for ws in self.workspaces:
            manifests = MEMBER_MANIFESTS[ws.tool]
            same_tool = [w for w in self.workspaces if w.tool == ws.tool]
            covered = {m for w in same_tool for m in w.members} | {w.root for w in same_tool}
            for proj in self.projects.values():
                p = proj.path
                if proj.ecosystem != ws.ecosystem or p == ws.root or not under(p, ws.root):
                    continue
                if not any(m in proj.manifests for m in manifests):
                    continue
                if p in covered or self._excluded(ws, p):
                    continue
                # 由更深的同类 workspace 管理
                if any(w.root != ws.root and depth(w.root) > depth(ws.root) and under(p, w.root) for w in same_tool):
                    continue
                if ws.tool == "cargo" and isinstance(proj.data.get("workspace"), dict):
                    continue
                ws.undeclared.append(p)

    def _assign_members(self) -> None:
        for ws in sorted(self.workspaces, key=lambda w: -depth(w.root)):
            for m in ws.members:
                proj = self.projects.get((m, ws.ecosystem))
                if proj is not None and proj.workspace is None:
                    proj.workspace = ws.root

    def project_list(self) -> list[Project]:
        return sorted(self.projects.values(), key=lambda p: (p.path, p.ecosystem))

    def top_level(self) -> list[Project]:
        return [p for p in self.project_list() if p.workspace is None]


def _get(data: dict, *keys: str):
    cur = data
    for k in keys:
        if not isinstance(cur, dict):
            return None
        cur = cur.get(k)
    return cur


def parse_pnpm_packages(text: str) -> list[str]:
    """从 pnpm-workspace.yaml 中提取 packages 列表（仅支持该字段常见写法，不依赖 YAML 库）。"""
    pkgs: list[str] = []
    in_packages = False
    for raw in text.splitlines():
        stripped = raw.strip()
        if not stripped or stripped.startswith("#"):
            continue
        top_level = not raw[0].isspace() and not stripped.startswith("-")
        if top_level:
            in_packages = stripped.startswith("packages:")
            rest = stripped[len("packages:") :].strip() if in_packages else ""
            if in_packages and rest.startswith("["):
                pkgs.extend(_unquote(x) for x in rest.strip("[]").split(",") if x.strip())
                in_packages = False
            continue
        if in_packages and stripped.startswith("-"):
            item = stripped[1:].split(" #", 1)[0].strip()
            if item:
                pkgs.append(_unquote(item))
    return pkgs


def _unquote(s: str) -> str:
    return s.strip().strip("'\"")


def parse_go_work(text: str) -> list[str]:
    uses: list[str] = []
    in_block = False
    for line in text.splitlines():
        s = line.split("//", 1)[0].strip()
        if not s:
            continue
        if in_block:
            if s == ")":
                in_block = False
            else:
                uses.append(_unquote(s))
        elif re.match(r"use\b", s):
            rest = s[3:].strip()
            if rest == "(":
                in_block = True
            elif rest:
                uses.append(_unquote(rest))
    return uses


_INCLUDE_PAREN = re.compile(r"\binclude\s*\(([^)]*)\)", re.S)
_INCLUDE_BARE = re.compile(r"^\s*include\s+([^\n(]+)$", re.M)
_QUOTED = re.compile(r"[\"']([^\"']+)[\"']")


def parse_gradle_includes(text: str) -> list[str]:
    text = re.sub(r"//[^\n]*", "", text)
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    found: list[str] = []
    for m in list(_INCLUDE_PAREN.finditer(text)) + list(_INCLUDE_BARE.finditer(text)):
        found.extend(_QUOTED.findall(m.group(1)))
    out = []
    for item in found:
        path = item.strip(":").replace(":", "/")
        if path and path not in out:
            out.append(path)
    return out


def git_ls_files(root: Path) -> list[str] | None:
    try:
        res = subprocess.run(
            ["git", "-C", str(root), "ls-files", "-z"], capture_output=True, timeout=60, check=False
        )
    except (OSError, subprocess.TimeoutExpired):
        return None
    if res.returncode != 0:
        return None
    return [p for p in res.stdout.decode("utf-8", "replace").split("\0") if p]


def classify(scan: Scan) -> tuple[str, list[str]]:
    """返回 (形态, 依据)。形态取值：single-project / workspace / monorepo / multi-language-monorepo / unknown。"""
    projects = scan.project_list()
    if not projects:
        return "unknown", ["未找到任何已知的项目清单文件"]
    ecos = sorted({p.ecosystem for p in projects})
    if len(ecos) >= 2:
        detail = "、".join(f"{e}（{sum(p.ecosystem == e for p in projects)} 个清单目录）" for e in ecos)
        return "multi-language-monorepo", [f"检测到多种生态：{detail}"]
    # 顶层单元：有成员的 workspace 根（不论根目录本身是否为项目）+ 不属于任何 workspace 的项目
    roots = sorted({w.root for w in scan.workspaces if w.members}, key=depth)
    outer = [r for r in roots if not any(o != r and under(r, o) for o in roots)]
    units = list(outer)
    for p in scan.top_level():
        if p.path not in units and not any(under(p.path, r) for r in outer):
            units.append(p.path)
    loose = [p.path for p in scan.top_level() if any(p.path != r and under(p.path, r) for r in outer)]
    if len(units) == 1 and outer:
        ws = [w for w in scan.workspaces if w.root == outer[0] and w.members]
        reasons = [f"{w.tool} workspace 根 `{w.root}` 管理 {len(w.members)} 个成员" for w in ws]
        if loose:
            reasons.append(f"另有 {len(loose)} 个位于根内但不属于 workspace 的项目（已排除或未声明）")
        return "workspace", reasons
    if len(units) == 1:
        return "single-project", [f"只有一个 {ecos[0]} 项目：`{units[0]}`"]
    paths = "、".join(f"`{u}`" for u in units[:5])
    return "monorepo", [f"同一生态（{ecos[0]}）存在 {len(units)} 个独立顶层单元：{paths}"]
