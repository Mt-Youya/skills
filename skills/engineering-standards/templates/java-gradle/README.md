# Gradle 模板

单模块 Gradle 项目，Kotlin DSL 构建脚本，Java 21 工具链。

## 文件

- `settings.gradle.kts`：根项目名
- `build.gradle.kts`：`java` 与 `application` 插件、工具链
- `gradle/libs.versions.toml`：版本目录，依赖版本集中在此
- `src/main/java/com/example/App.java`：示例入口
- `.gitignore`：忽略 `.gradle/`、`build/` 与 `.env`

## 使用

1. 把本目录内容（不含本 README）复制到新仓库根目录。
2. 按实际项目替换示例名称（`app`、`acme`、`com.example`、`example.com/app` 等）。
3. 写项目自己的 README.md，说明用途、安装、构建与测试命令。
4. 运行下方验证命令；首次安装后提交生成的锁文件。

## 验证

```bash
gradle wrapper
./gradlew build
python3 ../../engineering-governance/scripts/repo_check.py .
```

## 说明

- 生成后提交 `gradlew`、`gradlew.bat` 与 `gradle/wrapper/`。
- 多模块时在 `settings.gradle.kts` 中 `include`，共享构建逻辑放 convention plugin。

## 相关规范

- [Java](../../engineering-standards-reference/languages/java/README.md)
