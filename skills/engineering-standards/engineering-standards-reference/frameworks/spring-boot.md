# 框架扩展：Spring Boot

## 目的

说明 Spring Boot 项目在 [Java 规范](../languages/java/README.md) 之上增加或收紧的约定，
并划清哪些属于框架、哪些属于语言。

## 适用范围

使用 Spring Boot 3.x 及以上的 Maven / Gradle 项目。非 Spring 的 Java 项目不适用本文件。

## 规则

### MUST

- 依赖版本 MUST 由 Spring Boot 的依赖管理统一提供（`spring-boot-starter-parent` 或导入
  `spring-boot-dependencies` BOM / Gradle 插件），不在各模块重复指定受管依赖的版本。
- 带 `@SpringBootApplication` 的主类 MUST 位于根包（如 `com.acme.billing`），
  使组件扫描覆盖所有子包。
- 敏感配置 MUST 通过环境变量或外部配置注入，MUST NOT 写入提交的 `application*.yml`
  （见 [配置与密钥](../general/configuration-and-secrets.md)）。

### SHOULD

- 配置文件 SHOULD 使用 `src/main/resources/application.yml`（或 `.properties`），
  环境差异用 profile 文件（`application-<profile>.yml`）。
- 配置项 SHOULD 绑定到 `@ConfigurationProperties` 类，而非到处使用 `@Value`。
- 多模块时，只有可启动的应用模块 SHOULD 应用 Spring Boot 打包插件；库模块不打可执行 jar。
- 测试 SHOULD 优先用切片测试（`@WebMvcTest`、`@DataJpaTest` 等），`@SpringBootTest` 用于少量集成测试。

### MAY

- MAY 使用 Testcontainers 做集成测试，但需标记为非默认测试或确保 CI 有容器环境。

## 不属于本框架规范的内容

以下由 Java 规范定义，此处不重复：标准目录布局、包命名、Wrapper、多模块与版本目录、质量工具。

## 推荐示例

```text
src/main/java/com/acme/billing/
├── BillingApplication.java       # @SpringBootApplication
├── invoice/InvoiceController.java
└── invoice/InvoiceService.java
src/main/resources/
├── application.yml
└── application-local.yml
```

## 不推荐示例

- 主类放在 `com.acme.billing.app`，其他组件在 `com.acme.billing.invoice`，导致扫描不到。
- 在子模块 POM 中写 `<version>` 覆盖 Boot 管理的 Jackson 版本且无说明。

## 例外

需要覆盖受管依赖版本（如安全修复）时，在父构建中通过属性覆盖并在 ADR 记录。

## 自动检查

使用 Java 规范中的构建命令。`repo_check.py` 不做框架专项检查。

## 官方参考

核验日期：2026-12-11

- Spring Boot Reference，Structuring Your Code：<https://docs.spring.io/spring-boot/reference/using/structuring-your-code.html>
- Spring Boot，Dependency Management：<https://docs.spring.io/spring-boot/reference/using/build-systems.html>
- Spring Boot，Externalized Configuration：<https://docs.spring.io/spring-boot/reference/features/external-config.html>
- Spring Boot，Testing：<https://docs.spring.io/spring-boot/reference/testing/index.html>
