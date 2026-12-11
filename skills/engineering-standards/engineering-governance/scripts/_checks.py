"""repo_check 的规则层：基于 Scan 结果生成 error / warning / info 发现。

每条规则对应 engineering-standards-reference/ 中的一条或多条规范，`rule` 字段给出规范文件相对路径。
只读：不修改任何文件。
"""

from __future__ import annotations

import re
from collections import defaultdict

from _scan import Finding, Scan, depth, join, under

JS_LOCKS = ("pnpm-lock.yaml", "package-lock.json", "yarn.lock", "bun.lockb", "bun.lock", "npm-shrinkwrap.json")
PY_LOCKS = ("uv.lock", "poetry.lock", "pdm.lock", "Pipfile.lock")
README_NAMES = ("README.md", "README", "README.rst", "README.txt", "README.adoc", "README.zh.md")
LICENSE_PREFIXES = ("LICENSE", "LICENCE", "COPYING")
CI_MARKERS = (
    ".github/workflows",
    ".gitlab-ci.yml",
    ".circleci",
    "azure-pipelines.yml",
    "Jenkinsfile",
    ".buildkite",
    ".woodpecker.yml",
    "bitbucket-pipelines.yml",
)
SECRET_NAME = re.compile(r"(^|/)(\.env(\.[^/]*)?|id_rsa|id_ed25519|[^/]*\.pem|[^/]*\.p12|[^/]*\.pfx|\.npmrc\.local)$")
SECRET_ALLOW = re.compile(r"\.(example|sample|template|dist)$")
ARTIFACT_DIRS = ("node_modules/", "target/", ".venv/", "__pycache__/", "dist/", "build/", ".gradle/")
ADR_NAME = re.compile(r"^\d{4}-[a-z0-9]+(-[a-z0-9]+)*\.md$")
ADR_DIRS = ("docs/adr", "docs/decisions", "doc/adr", "adr")
BUILD_CMD = re.compile(
    r"\b(cargo|pnpm|npm|yarn|uv|poetry|pip|pytest|mvn|mvnw|gradle|gradlew|go (build|test|run)|make|just)\b"
)

R = {
    "layout": "general/repository-layout.md",
    "naming": "general/naming.md",
    "docs": "general/documentation.md",
    "testing": "general/testing.md",
    "secrets": "general/configuration-and-secrets.md",
    "deps": "general/dependencies-and-lockfiles.md",
    "ci": "general/ci-quality-gates.md",
    "license": "general/security-and-licensing.md",
    "adr": "general/exceptions-and-adr.md",
    "single": "repository-types/single-project.md",
    "workspace": "repository-types/workspace.md",
    "multi": "repository-types/multi-language-monorepo.md",
    "rust": "languages/rust/README.md",
    "js": "languages/typescript-javascript/README.md",
    "pnpm": "tools/pnpm.md",
    "python": "languages/python/README.md",
    "pyenv": "tools/python-env-managers.md",
    "java": "languages/java/README.md",
    "go": "languages/go/README.md",
}


class Checker:
    def __init__(self, scan: Scan, shape: str):
        self.s = scan
        self.shape = shape
        self.findings: list[Finding] = []

    def add(self, level: str, code: str, message: str, path: str = ".", rule: str | None = None) -> None:
        self.findings.append(Finding(level, code, message, path, R.get(rule, rule) if rule else None))

    def run(self) -> list[Finding]:
        for rel, err in self.s.parse_errors:
            self.add("error", "manifest-parse-error", f"清单无法解析：{err}", rel)
        self.general()
        self.workspaces()
        self.lockfiles()
        self.rust()
        self.js()
        self.python()
        self.java()
        self.go()
        self.multi_language()
        return self.findings

    # ---------- 通用 ----------
    def general(self) -> None:
        s = self.s
        root_files = s.files_in(".")
        readme = next((n for n in README_NAMES if n in root_files), None)
        if readme is None:
            self.add("error", "readme-missing", "根目录缺少 README。", ".", "docs")
        else:
            text = s.read_text(readme) or ""
            if len(text.strip()) < 200:
                self.add("warning", "readme-too-short", "根 README 少于 200 字符，可能缺少用途与命令说明。", readme, "docs")
            elif s.project_list() and not BUILD_CMD.search(text):
                self.add("info", "readme-no-commands", "根 README 未提到构建或测试命令。", readme, "docs")

        if ".gitignore" not in root_files:
            self.add("warning", "gitignore-missing", "根目录缺少 .gitignore。", ".", "layout")

        if s.project_list():
            if not any(n.upper().startswith(LICENSE_PREFIXES) for n in root_files):
                private = any(p.data.get("private") is True for p in s.project_list() if p.ecosystem == "js" and p.path == ".")
                level = "info" if private else "warning"
                self.add(level, "license-missing", "根目录缺少许可证文件（LICENSE / COPYING）。", ".", "license")
            if not any((s.root / m).exists() for m in CI_MARKERS):
                self.add("warning", "ci-missing", "未发现 CI 配置（如 .github/workflows/、.gitlab-ci.yml）。", ".", "ci")

        self.tracked_files()
        self.case_conflicts()
        self.adr_names()
        if self.shape == "single-project":
            for d in ("apps", "packages", "crates", "services", "libs"):
                p = s.root / d
                if p.is_dir() and not any(p.iterdir()):
                    self.add("info", "empty-monorepo-dir", f"单项目仓库中存在空目录 `{d}/`，不必预建。", d, "single")

    def tracked_files(self) -> None:
        tracked = self.s.tracked
        if tracked is None:
            self.add("info", "git-unavailable", "非 Git 仓库或 git 不可用，跳过已跟踪文件检查。")
            return
        reported = set()
        for f in tracked:
            if SECRET_NAME.search(f) and not SECRET_ALLOW.search(f):
                self.add("error", "secret-file-tracked", "疑似密钥或环境文件被 Git 跟踪（未读取内容）。", f, "secrets")
            parts = f.split("/")
            for i, part in enumerate(parts[:-1]):
                if part + "/" in ARTIFACT_DIRS:
                    prefix = "/".join(parts[: i + 1])
                    if prefix not in reported:
                        reported.add(prefix)
                        self.add("warning", "artifact-tracked", f"构建产物或依赖目录被 Git 跟踪：`{prefix}/`。", prefix, "layout")
                    break
        gitignore = self.s.read_text(".gitignore") or ""
        if ".gitignore" in self.s.files_in(".") and not re.search(r"^\s*/?\.env", gitignore, re.M):
            self.add("info", "gitignore-env", ".gitignore 未忽略 `.env`。", ".gitignore", "secrets")

    def case_conflicts(self) -> None:
        files = self.s.tracked if self.s.tracked is not None else self.s.all_files()
        seen: dict[str, str] = {}
        for f in files:
            key = f.lower()
            if key in seen and seen[key] != f:
                self.add("error", "case-conflict", f"路径仅大小写不同：`{seen[key]}` 与 `{f}`。", f, "naming")
            seen.setdefault(key, f)

    def adr_names(self) -> None:
        for d in ADR_DIRS:
            for name in self.s.files_in(d):
                if not name.endswith(".md") or name.upper() in ("README.MD", "TEMPLATE.MD", "INDEX.MD"):
                    continue
                if not ADR_NAME.match(name):
                    self.add("warning", "adr-name", f"ADR 文件名应为 `NNNN-title.md`：`{name}`。", join(d, name), "adr")

    # ---------- workspace 一致性 ----------
    def workspaces(self) -> None:
        for ws in self.s.workspaces:
            label = f"{ws.tool} workspace（{ws.root}）"
            for pat in ws.missing:
                self.add("error", "workspace-member-missing", f"{label} 声明的 `{pat}` 未匹配到任何目录。", ws.root, "workspace")
            for d in ws.no_manifest:
                level = "error" if ws.tool in ("cargo", "maven", "gradle", "go-work") else "warning"
                self.add(level, "workspace-member-no-manifest", f"{label} 匹配到的目录缺少清单文件。", d, "workspace")
            for d in ws.undeclared:
                self.add("warning", "workspace-member-undeclared", f"目录含清单但未被 {label} 声明或排除。", d, "workspace")
            if ws.tool == "pnpm":
                for d in ws.no_manifest:
                    if self.s.has(d, "Cargo.toml"):
                        self.add("error", "pnpm-glob-matches-cargo", "pnpm packages glob 匹配到 Cargo crate 目录。", d, "multi")

    # ---------- 锁文件 ----------
    def lockfiles(self) -> None:
        s = self.s
        for d, names in s.files.items():
            js = [n for n in JS_LOCKS if n in names]
            if len(js) > 1:
                self.add("error", "multiple-js-lockfiles", f"同一目录存在多个 JS 锁文件：{', '.join(js)}。", d, "deps")
            py = [n for n in PY_LOCKS if n in names]
            if len(py) > 1:
                self.add("warning", "multiple-python-lockfiles", f"同一目录存在多个 Python 锁文件：{', '.join(py)}。", d, "pyenv")
        for ws in s.workspaces:
            locks = {"cargo": ("Cargo.lock",), "pnpm": JS_LOCKS, "npm": JS_LOCKS, "uv": PY_LOCKS}.get(ws.tool, ())
            for m in ws.members:
                for lock in locks:
                    if s.has(m, lock):
                        self.add("error", "member-lockfile", f"{ws.tool} workspace 成员目录内有多余的 `{lock}`，锁文件应只在根部。", join(m, lock), "deps")

    # ---------- Rust ----------
    def rust(self) -> None:
        s = self.s
        for p in s.project_list():
            if p.ecosystem != "rust":
                continue
            ws = p.data.get("workspace")
            pkg = p.data.get("package")
            if isinstance(ws, dict) and not isinstance(pkg, dict) and "resolver" not in ws:
                self.add("error", "cargo-virtual-no-resolver", "Cargo 虚拟清单未设置 `workspace.resolver`。", join(p.path, "Cargo.toml"), "rust")
            if p.workspace is None and isinstance(pkg, dict):
                has_bin = s.abs(p.path).joinpath("src", "main.rs").exists() or "bin" in p.data
                if has_bin and not s.has(p.path, "Cargo.lock"):
                    self.add("warning", "cargo-lock-missing", "二进制 crate 缺少 Cargo.lock（应提交）。", p.path, "rust")
            if isinstance(ws, dict) and not s.has(p.path, "Cargo.lock"):
                self.add("warning", "cargo-lock-missing", "Cargo workspace 根缺少 Cargo.lock（应提交）。", p.path, "rust")

    # ---------- JS ----------
    def js(self) -> None:
        s = self.s
        js_tops = [p for p in s.top_level() if p.ecosystem == "js"]
        for p in js_tops:
            if not p.data.get("packageManager"):
                self.add("warning", "package-manager-missing", "顶层 package.json 未设置 `packageManager`。", join(p.path, "package.json"), "js")
            names = s.files_in(p.path)
            if not any(n in names for n in (".node-version", ".nvmrc", ".tool-versions")) and "engines" not in p.data:
                self.add("info", "node-version-unpinned", "未固定 Node 版本（.node-version / .nvmrc / engines）。", p.path, "js")
            if not any(n in names for n in JS_LOCKS):
                self.add("warning", "js-lockfile-missing", "顶层 JS 项目缺少锁文件。", p.path, "deps")
        for ws in s.workspaces:
            if ws.tool not in ("pnpm", "npm"):
                continue
            root = s.projects.get((ws.root, "js"))
            if root is not None and root.data.get("private") is not True:
                self.add("warning", "workspace-root-not-private", "workspace 根 package.json 应设置 `\"private\": true`。", join(ws.root, "package.json"), "pnpm")
            if ws.tool != "pnpm":
                continue
            internal = {s.projects[(m, "js")].name for m in ws.members if (m, "js") in s.projects}
            internal.discard(None)
            for m in ws.members:
                proj = s.projects.get((m, "js"))
                if proj is None:
                    continue
                for section in ("dependencies", "devDependencies", "peerDependencies", "optionalDependencies"):
                    deps = proj.data.get(section)
                    if not isinstance(deps, dict):
                        continue
                    for name, spec in deps.items():
                        if name in internal and isinstance(spec, str) and not spec.startswith("workspace:"):
                            self.add("warning", "pnpm-internal-not-workspace-protocol", f"内部依赖 `{name}` 未使用 `workspace:` 协议（{section}）。", join(m, "package.json"), "pnpm")

    # ---------- Python ----------
    def python(self) -> None:
        s = self.s
        for p in s.project_list():
            if p.ecosystem != "python":
                continue
            names = s.files_in(p.path)
            if "pyproject.toml" not in p.manifests:
                self.add("warning", "pyproject-missing", "Python 项目只有 setup.py，建议使用 pyproject.toml。", p.path, "python")
                continue
            data = p.data
            is_poetry = isinstance(data.get("tool", {}).get("poetry"), dict) if isinstance(data.get("tool"), dict) else False
            if "project" not in data and not is_poetry:
                self.add("info", "pyproject-no-project", "pyproject.toml 无 `[project]` 表（可能只是工具配置）。", join(p.path, "pyproject.toml"), "python")
                continue
            if "project" in data and "requires-python" not in data["project"]:
                self.add("warning", "requires-python-missing", "`[project]` 未声明 `requires-python`。", join(p.path, "pyproject.toml"), "python")
            if p.workspace is None and not any(n in names for n in PY_LOCKS):
                self.add("info", "python-lockfile-missing", "Python 项目没有锁文件（应用应提交锁文件）。", p.path, "pyenv")

    # ---------- Java ----------
    def java(self) -> None:
        s = self.s
        for p in s.project_list():
            if p.ecosystem != "java":
                continue
            has_maven = "pom.xml" in p.manifests
            has_gradle = any(m.startswith(("build.gradle", "settings.gradle")) for m in p.manifests)
            if has_maven and has_gradle:
                self.add("warning", "maven-gradle-both", "同一目录同时存在 Maven 与 Gradle 构建文件。", p.path, "java")
            if p.workspace is not None:
                continue
            names = s.files_in(p.path)
            if has_maven and "mvnw" not in names:
                self.add("warning", "maven-wrapper-missing", "Maven 项目未提交 Wrapper（mvnw）。", p.path, "java")
            if has_gradle and "gradlew" not in names:
                self.add("warning", "gradle-wrapper-missing", "Gradle 项目未提交 Wrapper（gradlew）。", p.path, "java")
        for p in s.project_list():
            if p.ecosystem != "java":
                continue
            packaging = p.data.get("pom", {}).get("packaging")
            is_aggregator = packaging == "pom" or any(w.root == p.path for w in s.workspaces if w.ecosystem == "java")
            if not is_aggregator and not (s.abs(p.path) / "src" / "main").is_dir() and not (s.abs(p.path) / "src" / "test").is_dir():
                self.add("info", "java-src-layout", "未找到 `src/main` 或 `src/test` 标准目录。", p.path, "java")

    # ---------- Go ----------
    def go(self) -> None:
        s = self.s
        for p in s.project_list():
            if p.ecosystem != "go":
                continue
            if not p.data.get("module"):
                self.add("error", "go-module-missing", "go.mod 缺少 `module` 指令。", join(p.path, "go.mod"), "go")
            if p.data.get("has_require") and not s.has(p.path, "go.sum"):
                self.add("error", "go-sum-missing", "go.mod 有依赖但缺少 go.sum。", p.path, "go")
            if (s.abs(p.path) / "src").is_dir():
                self.add("info", "go-src-dir", "Go 模块下存在 `src/` 目录，Go 不使用该约定。", join(p.path, "src"), "go")

    # ---------- 多语言 ----------
    def multi_language(self) -> None:
        if self.shape != "multi-language-monorepo":
            return
        tops_by_dir: dict[str, list[str]] = defaultdict(list)
        for p in self.s.project_list():
            tops_by_dir[p.path].append(p.ecosystem)
        for d, ecos in sorted(tops_by_dir.items()):
            real = [e for e in ecos if not (e == "js" and d == "." and self._tooling_only_root())]
            if d != "." and len(real) > 1:
                self.add("info", "mixed-ecosystem-dir", f"同一目录同时是多个生态的项目：{', '.join(sorted(real))}。", d, "multi")

    def _tooling_only_root(self) -> bool:
        root = self.s.projects.get((".", "js"))
        return root is not None and root.data.get("private") is True


def summarize(findings: list[Finding]) -> dict[str, int]:
    out = {"error": 0, "warning": 0, "info": 0}
    for f in findings:
        out[f.level] += 1
    return out


def sort_findings(findings: list[Finding]) -> list[Finding]:
    rank = {"error": 0, "warning": 1, "info": 2}
    return sorted(findings, key=lambda f: (rank[f.level], f.path, f.code))


__all__ = ["Checker", "summarize", "sort_findings", "depth", "under"]
