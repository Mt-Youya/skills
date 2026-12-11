# Maven 模板

单模块 Maven 项目，Java 21。

## 文件

- `pom.xml`：坐标、`maven.compiler.release`、源码编码
- `src/main/java/com/example/App.java`：示例入口
- `.gitignore`：忽略 `target/` 与 `.env`

## 使用

1. 把本目录内容（不含本 README）复制到新仓库根目录。
2. 按实际项目替换示例名称（`app`、`acme`、`com.example`、`example.com/app` 等）。
3. 写项目自己的 README.md，说明用途、安装、构建与测试命令。
4. 运行下方验证命令；首次安装后提交生成的锁文件。

## 验证

```bash
mvn -B verify
python3 ../../engineering-governance/scripts/repo_check.py .
```

## 说明

- 建议运行 `mvn wrapper:wrapper` 生成并提交 Maven Wrapper，之后用 `./mvnw`。
- 多模块时把根 `pom.xml` 改为 `<packaging>pom</packaging>` 并在 `<modules>` 中声明子模块，版本放到 `<dependencyManagement>` 或 BOM。
- 测试依赖（如 JUnit）按团队选型添加。

## 相关规范

- [Java](../../engineering-standards-reference/languages/java/README.md)
- [Spring Boot（可选扩展）](../../engineering-standards-reference/frameworks/spring-boot.md)
