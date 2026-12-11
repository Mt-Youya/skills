# Java 规范

## 目的

为 Maven / Gradle 的单模块与多模块 Java 项目给出目录、包名、模块边界与版本治理的默认做法。

## 适用范围

含 `pom.xml` 或 `build.gradle(.kts)` / `settings.gradle(.kts)` 的项目。
Spring Boot 等框架约定见 [框架扩展：Spring Boot](../../frameworks/spring-boot.md)，不在此处定义。

## 规则

### 构建工具

- 项目 MUST 只用一种构建工具（Maven 或 Gradle）。
- 项目 MUST 提交构建工具 Wrapper（`mvnw` + `.mvn/wrapper/`，或 `gradlew` + `gradle/wrapper/`），
  README 与 CI MUST 使用 Wrapper 而不是全局安装的版本。
- Java 版本 MUST 在构建中显式声明（Maven `maven.compiler.release`，Gradle toolchain）。
- Gradle 新项目 SHOULD 使用 Kotlin DSL（`.gradle.kts`）。

### 目录（MUST 遵循 Maven 标准布局，Gradle 默认相同）

| 路径                  | 内容     |
| --------------------- | -------- |
| `src/main/java/`      | 生产代码 |
| `src/main/resources/` | 生产资源 |
| `src/test/java/`      | 测试代码 |
| `src/test/resources/` | 测试资源 |

- 构建输出（`target/`、`build/`、`.gradle/`）MUST 被忽略。

### 包名与模块边界

- 包名 MUST 全小写，SHOULD 以组织反向域名开头（`com.acme.billing`）。
- 源文件目录 MUST 与包名一致；公开类名 MUST 与文件名一致。
- 包 SHOULD 按业务能力划分（`billing`、`invoice`），而不是只按技术层（`controller`、`service`、`dao`）铺满整个项目。
- 多模块项目中，模块依赖 MUST 无环；API / 契约模块 SHOULD NOT 依赖实现模块。
- 对外库 MAY 使用 JPMS（`module-info.java`）显式导出包。

### 多模块

- Maven：父 POM MUST 使用 `<packaging>pom</packaging>` 并在 `<modules>` 列出全部子模块；
  版本 SHOULD 在父 POM 的 `<dependencyManagement>` 与 `<pluginManagement>` 统一管理。
- Gradle：`settings.gradle(.kts)` MUST `include` 全部子项目；共享构建逻辑 SHOULD 放在
  convention plugin（`build-logic/` 或 `buildSrc/`），而非 `allprojects {}` / `subprojects {}`。
- 依赖版本 SHOULD 集中：Maven 用 BOM / `dependencyManagement`，Gradle 用版本目录 `gradle/libs.versions.toml`。

### 质量工具

- MUST 在 CI 运行 `test`（Maven `./mvnw verify`，Gradle `./gradlew check`）。
- SHOULD 配置格式化（如 Spotless）与静态检查（如 Checkstyle、Error Prone、SpotBugs）中的至少一种。

## 推荐示例

```text
acme-billing/                    # Maven 多模块
├── mvnw  .mvn/wrapper/
├── pom.xml                      # packaging=pom, modules: billing-api, billing-core
├── billing-api/pom.xml
│   └── src/main/java/com/acme/billing/api/
└── billing-core/pom.xml         # 依赖 billing-api
    ├── src/main/java/com/acme/billing/core/
    └── src/test/java/com/acme/billing/core/
```

```toml
# gradle/libs.versions.toml
[versions]
junit = "5.11.0"

[libraries]
junit-jupiter = { module = "org.junit.jupiter:junit-jupiter", version.ref = "junit" }
```

## 不推荐示例

- 没有 Wrapper，README 写“请安装 Maven 3.x”。
- 每个子模块各自写依赖版本号。
- Gradle 根脚本里用 `subprojects { ... }` 注入大量构建逻辑。
- 包名 `com.acme.Billing` 或目录与包声明不一致。

## 例外

遗留项目 MAY 保留非标准目录，但需在构建中显式配置并于 README 说明。

## 自动检查

```bash
./mvnw -B verify          # Maven
./gradlew check           # Gradle
```

`repo_check.py` 检查：Maven/Gradle 并存、Wrapper 是否存在、父 POM `<modules>` 与 Gradle `include`
是否指向存在的目录、标准源码目录是否存在。

## 官方参考

核验日期：2026-12-11

- Maven，Standard Directory Layout：<https://maven.apache.org/guides/introduction/introduction-to-the-standard-directory-layout.html>
- Maven，Multi-module：<https://maven.apache.org/guides/mini/guide-multiple-modules.html>
- Maven，Dependency Management / BOM：<https://maven.apache.org/guides/introduction/introduction-to-dependency-mechanism.html>
- Maven Wrapper：<https://maven.apache.org/tools/wrapper/>
- Gradle，Multi-project builds：<https://docs.gradle.org/current/userguide/multi_project_builds.html>
- Gradle，Version catalogs：<https://docs.gradle.org/current/userguide/version_catalogs.html>
- Gradle，Sharing build logic（convention plugins）：<https://docs.gradle.org/current/userguide/sharing_build_logic_between_subprojects.html>
- Gradle，Toolchains：<https://docs.gradle.org/current/userguide/toolchains.html>
- Java 语言规范，包名：<https://docs.oracle.com/javase/specs/jls/se21/html/jls-6.html#jls-6.1>
