"""repo_check 的测试：在临时目录合成各形态仓库，断言形态、workspace 一致性与发现级别。

运行：python3 <scripts 目录>/test_repo_check.py
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPTS))

import repo_check  # noqa: E402
from _scan import parse_go_work, parse_gradle_includes, parse_pnpm_packages  # noqa: E402


def write(root: Path, rel: str, content: str) -> None:
    p = root / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(content)


def report(root: Path, *extra: str) -> dict:
    res = subprocess.run(
        [sys.executable, str(SCRIPTS / "repo_check.py"), str(root), "--format", "json", *extra],
        capture_output=True,
        text=True,
        check=False,
    )
    assert res.returncode in (0, 1), res.stderr
    return json.loads(res.stdout)


def codes(rep: dict, level: str | None = None) -> set[str]:
    return {f["code"] for f in rep["findings"] if level is None or f["level"] == level}


class ParseTests(unittest.TestCase):
    def test_pnpm_packages(self) -> None:
        text = "packages:\n  - 'apps/*'\n  - packages/*  # comment\n  - '!packages/legacy'\ncatalog:\n  react: ^18\n"
        self.assertEqual(parse_pnpm_packages(text), ["apps/*", "packages/*", "!packages/legacy"])

    def test_pnpm_inline(self) -> None:
        self.assertEqual(parse_pnpm_packages("packages: ['a/*', \"b/*\"]\n"), ["a/*", "b/*"])

    def test_go_work(self) -> None:
        self.assertEqual(parse_go_work("go 1.22\nuse (\n  ./a\n  ./b // note\n)\n"), ["./a", "./b"])
        self.assertEqual(parse_go_work("go 1.22\nuse ./mod\n"), ["./mod"])

    def test_gradle_includes(self) -> None:
        text = 'include(":apps:api", ":libs:core")\ninclude "tools:cli"\n// include(":disabled")\n'
        self.assertEqual(parse_gradle_includes(text), ["apps/api", "libs/core", "tools/cli"])


class RustTests(unittest.TestCase):
    def test_virtual_workspace(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "Cargo.toml", '[workspace]\nresolver = "3"\nmembers = ["crates/*"]\nexclude = ["crates/old"]\n')
            write(root, "crates/core/Cargo.toml", '[package]\nname = "core"\nversion = "0.1.0"\nedition = "2024"\n')
            write(root, "crates/old/Cargo.toml", '[package]\nname = "old"\nversion = "0.1.0"\nedition = "2024"\n')
            write(root, "crates/stray/Cargo.toml", '[package]\nname = "stray"\nversion = "0.1.0"\nedition = "2024"\n')
            write(root, "crates/stray/Cargo.lock", "")
            write(root, "README.md", "A rust workspace.\n\nRun `cargo test --workspace` to test.\n" + "x" * 160)
            write(root, "LICENSE", "MIT")
            write(root, ".gitignore", "target/\n")
            write(root, ".github/workflows/ci.yml", "name: ci\n")
            rep = report(root)
            self.assertEqual(rep["shape"], "workspace")
            ws = rep["workspaces"][0]
            self.assertEqual(ws["members"], ["crates/core", "crates/stray"])
            self.assertNotIn("crates/old", ws["members"])
            self.assertIn("member-lockfile", codes(rep, "error"))
            self.assertIn("cargo-lock-missing", codes(rep, "warning"))

    def test_missing_resolver(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "Cargo.toml", '[workspace]\nmembers = ["crates/core"]\n')
            write(root, "crates/core/Cargo.toml", '[package]\nname = "core"\nversion = "0.1.0"\nedition = "2024"\n')
            rep = report(root)
            self.assertIn("cargo-virtual-no-resolver", codes(rep, "error"))

    def test_single_crate(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "Cargo.toml", '[package]\nname = "app"\nversion = "0.1.0"\nedition = "2024"\n')
            write(root, "src/main.rs", "fn main() {}\n")
            write(root, "README.md", "app\n\nBuild with `cargo build`.\n" + "x" * 160)
            rep = report(root)
            self.assertEqual(rep["shape"], "single-project")
            self.assertIn("cargo-lock-missing", codes(rep, "warning"))


class PnpmTests(unittest.TestCase):
    def test_workspace_and_protocol(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "pnpm-workspace.yaml", "packages:\n  - apps/*\n  - packages/*\n")
            write(root, "package.json", '{"name": "root", "private": true, "packageManager": "pnpm@10.0.0"}\n')
            write(root, ".node-version", "22\n")
            write(root, "pnpm-lock.yaml", "lockfileVersion: '9.0'\n")
            write(root, "apps/web/package.json", '{"name": "@acme/web", "dependencies": {"@acme/ui": "^1.0.0"}}\n')
            write(root, "packages/ui/package.json", '{"name": "@acme/ui", "version": "1.0.0"}\n')
            write(root, "packages/empty/note.txt", "not a package\n")
            write(root, "README.md", "Monorepo. Run `pnpm test`.\n" + "x" * 180)
            write(root, "LICENSE", "MIT")
            write(root, ".gitignore", "node_modules/\n.env\n")
            write(root, ".github/workflows/ci.yml", "name: ci\n")
            rep = report(root)
            self.assertEqual(rep["shape"], "workspace")
            ws = rep["workspaces"][0]
            self.assertEqual(sorted(ws["members"]), ["apps/web", "packages/ui"])
            self.assertIn("packages/empty", ws["no_manifest"])
            self.assertIn("pnpm-internal-not-workspace-protocol", codes(rep, "warning"))
            self.assertNotIn("package-manager-missing", codes(rep))

    def test_glob_matches_cargo(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "pnpm-workspace.yaml", "packages:\n  - '**'\n")
            write(root, "package.json", '{"name": "root", "private": true}\n')
            write(root, "crates/core/Cargo.toml", '[package]\nname = "core"\nversion = "0.1.0"\nedition = "2024"\n')
            rep = report(root)
            self.assertEqual(rep["shape"], "multi-language-monorepo")
            self.assertIn("pnpm-glob-matches-cargo", codes(rep, "error"))


class PythonTests(unittest.TestCase):
    def test_uv_workspace(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "pyproject.toml", '[project]\nname = "root"\nversion = "0.1.0"\nrequires-python = ">=3.12"\n\n[tool.uv.workspace]\nmembers = ["packages/*"]\n')
            write(root, "uv.lock", "version = 1\n")
            write(root, "packages/lib/pyproject.toml", '[project]\nname = "lib"\nversion = "0.1.0"\nrequires-python = ">=3.12"\n\n[build-system]\nrequires = ["hatchling"]\nbuild-backend = "hatchling.build"\n')
            write(root, "packages/lib/uv.lock", "version = 1\n")
            write(root, "README.md", "Python workspace. Test with `uv run pytest`.\n" + "x" * 160)
            rep = report(root)
            self.assertEqual(rep["shape"], "workspace")
            self.assertIn("member-lockfile", codes(rep, "error"))


class JavaTests(unittest.TestCase):
    def test_maven_modules(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "pom.xml", '<project><artifactId>root</artifactId><packaging>pom</packaging><modules><module>services/api</module><module>missing</module></modules></project>\n')
            write(root, "services/api/pom.xml", '<project><artifactId>api</artifactId></project>\n')
            write(root, "services/api/src/main/java/App.java", "class App {}\n")
            write(root, "mvnw", "#!/bin/sh\n")
            write(root, "README.md", "Java. Build with `./mvnw verify`.\n" + "x" * 170)
            rep = report(root)
            self.assertEqual(rep["shape"], "workspace")
            self.assertIn("workspace-member-missing", codes(rep, "error"))

    def test_gradle_includes(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "settings.gradle.kts", 'rootProject.name = "demo"\ninclude(":libs:core")\n')
            write(root, "libs/core/build.gradle.kts", 'plugins { id("java") }\n')
            write(root, "gradlew", "#!/bin/sh\n")
            write(root, "README.md", "x" * 220)
            rep = report(root)
            self.assertEqual(rep["workspaces"][0]["members"], ["libs/core"])


class GoTests(unittest.TestCase):
    def test_go_work_and_sum(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "go.work", "go 1.22\nuse (\n  ./cmd/server\n  ./libs/core\n)\n")
            write(root, "cmd/server/go.mod", "module example.com/server\n\ngo 1.22\n\nrequire example.com/lib v0.0.0\n")
            write(root, "cmd/server/src/main.go", "package main\n")
            write(root, "libs/core/go.mod", "module example.com/core\n\ngo 1.22\n")
            write(root, "libs/core/go.sum", "")
            write(root, "README.md", "Go services. Run `go test ./...`.\n" + "x" * 170)
            rep = report(root)
            self.assertEqual(rep["shape"], "workspace")
            self.assertIn("go-sum-missing", codes(rep, "error"))
            self.assertIn("go-src-dir", codes(rep, "info"))


class GeneralTests(unittest.TestCase):
    def test_secrets_and_artifacts(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            write(root, "package.json", '{"name": "app", "private": true}\n')
            write(root, ".env", "TOKEN=secret\n")
            write(root, ".env.example", "TOKEN=\n")
            write(root, "dist/index.js", "")
            write(root, "README.md", "x" * 220)
            subprocess.run(["git", "add", "-A"], cwd=root, check=True)
            rep = report(root)
            self.assertIn("secret-file-tracked", codes(rep, "error"))
            self.assertIn("artifact-tracked", codes(rep, "warning"))
            self.assertTrue(all(".env.example" not in f["path"] for f in rep["findings"]))

    def test_case_conflict(self) -> None:
        # 大小写不敏感的文件系统（macOS 默认）无法同时创建两个文件，用 git 索引模拟
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            blob = subprocess.run(
                ["git", "hash-object", "-w", "--stdin"], cwd=root, input="", capture_output=True, text=True, check=True
            ).stdout.strip()
            for name in ("src/Main.ts", "src/main.ts"):
                subprocess.run(
                    ["git", "update-index", "--add", "--cacheinfo", f"100644,{blob},{name}"], cwd=root, check=True
                )
            rep = report(root)
            self.assertIn("case-conflict", codes(rep, "error"))

    def test_fixtures_ignored(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "Cargo.toml", '[package]\nname = "app"\nversion = "0.1.0"\nedition = "2024"\n')
            write(root, "Cargo.lock", "")
            write(root, "fixtures/sample/Cargo.toml", '[workspace]\nmembers = ["does-not-exist"]\n')
            write(root, "README.md", "x" * 220)
            rep = report(root)
            self.assertEqual(len(rep["projects"]), 1)
            self.assertEqual(rep["workspaces"], [])

    def test_unknown_and_exclude(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "notes/readme.txt", "nothing here\n")
            self.assertEqual(report(root)["shape"], "unknown")
            write(root, "vendor/lib/Cargo.toml", '[workspace]\nmembers = ["nope"]\n')
            rep = report(root, "--exclude", "vendor/*")
            self.assertEqual(rep["shape"], "unknown")

    def test_fail_on_exit_code(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "Cargo.toml", '[workspace]\nmembers = ["crates/a"]\n')
            write(root, "crates/a/Cargo.toml", '[package]\nname = "a"\nversion = "0.1.0"\nedition = "2024"\n')
            res = subprocess.run(
                [sys.executable, str(SCRIPTS / "repo_check.py"), str(root), "--fail-on", "error"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(res.returncode, 1)
            bad = subprocess.run(
                [sys.executable, str(SCRIPTS / "repo_check.py"), str(root / "nope")], capture_output=True, text=True
            )
            self.assertEqual(bad.returncode, 2)

    def test_module_api(self) -> None:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            write(root, "go.mod", "module example.com/x\n\ngo 1.22\n")
            rep = repo_check.build_report(str(root), [])
            self.assertEqual(rep["shape"], "single-project")


if __name__ == "__main__":
    unittest.main()
