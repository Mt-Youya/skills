# 语言规范

各语言按自身生态惯例编写，不要求目录结构一致。语言规范只写该语言通用的规则；
框架约定放 [`../frameworks/`](../frameworks/)，可替换工具放 [`../tools/`](../tools/)。

| 语言                    | 规范                                                               | 相关工具规范                                      |
| ----------------------- | ------------------------------------------------------------------ | ------------------------------------------------- |
| Rust                    | [rust/README.md](rust/README.md)                                   | Cargo（内含于语言规范）                           |
| TypeScript / JavaScript | [typescript-javascript/README.md](typescript-javascript/README.md) | [pnpm](../tools/pnpm.md)                          |
| Python                  | [python/README.md](python/README.md)                               | [uv / Poetry 等](../tools/python-env-managers.md) |
| Java                    | [java/README.md](java/README.md)                                   | Maven / Gradle（内含于语言规范）                  |
| Go                      | [go/README.md](go/README.md)                                       | go 命令（内含于语言规范）                         |

Cargo、Go 工具链、Maven/Gradle 与语言绑定紧密，直接写在语言规范内；
pnpm 与 uv/Poetry 属于同一语言下可替换的选择，单独放在工具层。

## 新增语言的最低内容

1. 项目清单与工具链版本固定方式；
2. 源码、测试、示例的标准位置；
3. 单项目与多项目（workspace / 多模块）的组织；
4. 依赖与锁文件策略；
5. 格式化、Lint、测试的门禁命令；
6. 官方参考链接与核验日期。
