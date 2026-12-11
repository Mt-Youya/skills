---
name: java-project
description: Creates, reviews, or adjusts Java projects built with Maven or Gradle — standard source layout, single and multi-module builds, parent POM / BOM or Gradle version catalogs and convention plugins, committed wrappers, reproducible dependency versions, and test gates. Use when the user edits pom.xml or build.gradle(.kts)/settings.gradle(.kts), adds a module, centralizes versions, asks "Maven 多模块", "Gradle 多项目怎么组织", or when repository-analyzer reports Java findings. Treats Spring Boot as an optional framework extension, not a default. Not for Kotlin-specific conventions, Android builds, or switching between Maven and Gradle without user approval.
license: MIT
metadata:
  version: "0.1.0"
  language: "zh-CN"
  author: "Cyrus Doyle"
  suite: "engineering-standards"
---

# Java 项目（Maven / Gradle）

## 规范位置

规范位于同级 Skill `engineering-standards-reference`（路径 `../engineering-standards-reference/`）。开始前先确认 `../engineering-standards-reference/SKILL.md` 是否存在：

- 存在：直接按需读取。
- 缺失：告诉用户缺少该 Skill，并给出安装命令（与本 Skill 装在同一个 Agent 和范围，必要时加 `-a <agent>` 或 `-g`）：
  `npx skills add Mt-Youya/skills --skill engineering-standards-reference`。**用户同意后才执行，不要静默安装。**
  用户拒绝或无法联网时，改读 <https://github.com/Mt-Youya/skills/tree/main/skills/engineering-standards/engineering-standards-reference>，并说明此次规范来自线上 main 分支，可能与已装版本不一致。

## 何时使用

- 新建 Maven 或 Gradle 的单模块 / 多模块项目；
- 新增模块，集中管理依赖版本与插件；
- 审查构建文件、Wrapper、目录布局；
- 项目使用 Spring Boot 时，额外加载框架规范。

不适用：Kotlin 专属约定、Android 构建；在 Maven 与 Gradle 之间切换（需用户决定）；业务分层设计。

## 执行前检查

1. 识别构建工具：`pom.xml` → Maven；`settings.gradle(.kts)` / `build.gradle(.kts)` → Gradle。两者并存时停止并询问。
2. 确认 Wrapper：`mvnw` + `.mvn/wrapper/`，或 `gradlew` + `gradle/wrapper/`；记录版本。
3. 确认 JDK：`java -version`，以及 `maven.compiler.release` 或 Gradle toolchain 配置。
4. 多模块：对照 `<modules>` 或 `include(...)` 与实际含构建文件的目录。
5. 框架证据：依赖中有 `spring-boot-*` 时加载 [Spring Boot 规范](../engineering-standards-reference/frameworks/spring-boot.md)。

## 流程

1. **布局**：遵循 `src/main/java`、`src/main/resources`、`src/test/java`；不自造源码目录。
2. **单 / 多模块**：只有一个产物时保持单模块；共享库或多个可部署单元时使用多模块。
3. **版本集中**：
   - Maven：父 POM `<dependencyManagement>` 或导入 BOM；插件版本写在 `<pluginManagement>`；
   - Gradle：`gradle/libs.versions.toml` 版本目录；共享构建逻辑放 convention plugins（`build-logic/`），
     不用 `allprojects {}` 堆配置。
4. **Wrapper**：提交 Wrapper 脚本与配置；CI 使用 Wrapper 而非全局安装。
5. **新增模块**：创建目录与构建文件，加入 `<modules>` / `include`，继承父级或应用 convention plugin。
6. **运行门禁**（见“验证”）。

## 需读取的 references

- 必读：[Java 规范](../engineering-standards-reference/languages/java/README.md)。
- 多模块：[Workspace](../engineering-standards-reference/repository-types/workspace.md)。
- 使用 Spring Boot 时：[Spring Boot 规范](../engineering-standards-reference/frameworks/spring-boot.md)。

## 修改范围

- 允许：编辑 `pom.xml`、`build.gradle(.kts)`、`settings.gradle(.kts)`、`libs.versions.toml`；新增模块；
  新增 Wrapper（经用户同意，使用官方命令生成）。
- 禁止：升级依赖或插件版本（除非用户要求）；切换构建工具；修改发布仓库地址与凭据；
  删除模块；跳过测试（`-DskipTests`、`-x test`）作为通过门禁的手段。

## 验证

```bash
./mvnw -B verify
./gradlew build
python3 <skill-dir>/../engineering-governance/scripts/repo_check.py <root>
```

按实际构建工具二选一。没有 Wrapper 时使用本机 `mvn` / `gradle` 并在报告中说明。

## 输出格式

```markdown
## Java 检查结果

**构建工具**：Maven / Gradle（Wrapper 版本 …）
**JDK**：release N
**模块**：声明 N，实际 N，差异：…
**版本管理**：BOM / dependencyManagement / 版本目录
**框架**：无 / Spring Boot x.y（证据：…）
**改动**：…
**门禁**：verify ✅ / build ⚠️
**待确认**：…
```

## 歧义与高风险

- 父 POM 来自外部（公司父 POM 或 Spring Boot parent）：不替换，只在其约束内调整。
- 修改 `groupId` / `artifactId` / 包名影响发布与下游：高风险，确认后再改。
- Gradle 与 Maven 构建文件并存：询问哪个是事实来源，不删除另一个。
