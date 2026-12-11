# 规范例外与 ADR 机制

## 目的

允许项目在有理由时偏离规范，同时让偏离可见、可追溯、可复审。

## 适用范围

对本规范库中任意 MUST 或 SHOULD 规则的偏离，以及影响架构、依赖、目录结构的技术决策。

## 规则

### MUST

- 偏离 MUST 规则 MUST 有 ADR，写明：被偏离的规则（链接）、原因、影响范围、替代措施、复审时间。
- ADR MUST 存放在仓库内（推荐 `docs/adr/`），文件名 MUST 有递增编号：`NNNN-short-title.md`。
- 已接受的 ADR MUST NOT 被改写结论；决策变化时新建 ADR 并将旧 ADR 状态改为 `Superseded by NNNN`。

### SHOULD

- 偏离 SHOULD 规则 SHOULD 在 PR 描述或相关 README 中写一句理由；若长期存在，升级为 ADR。
- ADR SHOULD 简短（一页以内），使用下方模板。
- 自动检查的豁免 SHOULD 在配置中引用 ADR 编号。

### MAY

- MAY 使用 MADR 等更详细的模板。
- 例外 MAY 只作用于某个目录或成员项目，需在 ADR 中写清范围。

## ADR 模板

```markdown
# NNNN. 标题

- 状态：Proposed | Accepted | Superseded by NNNN | Deprecated
- 日期：YYYY-MM-DD
- 相关规范：<链接到被影响的规则>

## 背景

## 决策

## 后果（含正面、负面、需跟进事项）

## 复审时间（例外类 ADR 必填）
```

## 推荐示例

`docs/adr/0003-keep-yarn-for-legacy-admin.md`：说明 `apps/admin` 暂留 yarn 的原因、
迁移阻塞点与复审日期。

## 不推荐示例

- 在代码注释里写“这里不符合规范，先这样”。
- 直接修改旧 ADR 的决策内容，导致历史不可追溯。

## 例外

无。例外机制本身不设例外。

## 自动检查

`repo_check.py` 检查 `docs/adr/` 下文件名是否符合 `NNNN-title.md`。

## 官方参考

核验日期：2026-12-11

- Michael Nygard，Documenting Architecture Decisions：<https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions>
- ADR GitHub 组织：<https://adr.github.io/>
- MADR：<https://adr.github.io/madr/>
