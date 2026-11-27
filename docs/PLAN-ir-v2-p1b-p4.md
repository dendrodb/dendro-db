# IR v2 实施计划：P1b → P4（顺序 subagent 任务书）

> 设计：`docs/DESIGN-ir-v2-ssa.md`；P1a 已落地 `crates/dendro-ir`。
> 纪律：一次只做一个阶段；每阶段独立提交；测试/ clippy 全绿才进入下一阶段。
> 构建：定向 `-p dendro-ir -p dendro-sql`，16G 上限；禁止 workspace 全量/多 cargo 并发。
> 工作区有用户未提交 WIP：只 `git add` 本阶段明确文件，不提交其它改动。

## P1b：Plan ↔ SSA 结构桥

- 在 `crates/dendro-sql` 增加 `dendro-ir` 依赖与 `src/ssa_bridge.rs`。
- 现有 `Plan` 的每个变体映射为 `std.*` Op，保持计划树/DAG 形状：
  `Values/Scan/Filter/Join/SemiJoin/Aggregate/Distinct/Window/Cte/SubqueryScan/
  IterativeScan/Project/Sort/Limit/SetOp`。
- P1b 表达式先作为 **opaque `std.expr` 属性**（`Expr::to_string()` + 必要的别名/名称字段）；
  明确标注 P1c 会替换为表达式 SSA，不假装已完成。
- 反向 SSA → `Plan`；对当前 `Plan` 形状做 `Plan → SSA → Plan` 结构等价测试。
- 不改 `Plan` 公共 API/行为；不迁移重写链；`cargo test -p dendro-sql` 全绿。
- 交付：`ssa_bridge.rs`、roundtrip 测试、提交（中文 conventional commit）。

## P1c：定义驱动的 std Op + 表达式 SSA

分两步，避免把“定义生成器”和“表达式 lowering”混在一个大提交里。

### P1c-1：Op/Type 定义文件 + regen-ops

- 按 `docs/DESIGN-ir-op-defs.md`：`crates/dendro-ir/ops/std.td`（受限 TableGen-like DSL）
  + `cargo run -p dendro-ir --bin regen-ops` → `src/ops_gen.rs`（OpInfo/端口/trait/
  portability/source_hash），生成物提交。
- 先登记 P1b 用到的全部 `std.*` Op，以及 P1c-2 需要的表达式 Op 名；
  verifier 用注册表拒绝未知 Op/arity 不符；保留 `assemblyFormat` 字段但暂不生成 parser。
- 不改 P1b 行为；测试生成器确定性、未注册 Op 拒绝、P1b 现有 17 测试全绿。
- 交付：`ops/std.td`、`regen_ops` bin、`ops_gen.rs`、测试/提交。

### P1c-2：表达式 SSA

- 定义/生成 `std` 表达式 Op（const/column/binary/unary/cast/function/case/…），覆盖现有
  `sqlparser::Expr` 的核心子集；把 P1b 的 opaque `std.expr` 替换为 SSA。
- `Expr → SSA → Expr` roundtrip；现有 plan 测试/golden 全绿。
- 未覆盖表达式必须显式 `Unsupported`，不许静默转字符串。
- 交付：表达式 lowering/测试/提交。

## P2：重写链迁移

- 将 `optimize.rs` 的 6 条链逐条改为 SSA pass（或先做纯结构链，表达式相关链依赖 P1c）。
- 双跑：旧 `Plan` 链 vs SSA 链，计划文本/结果集/差分语料零差异后切默认。
- 每链一提交；不允许一次性删除旧路径。
- 交付：pass 框架 + 6 条链（按依赖分小步）+ 差分测试 + 提交。

## P3：前端接入

- `dendro-parse` 方言 AST → `dendro-sql` → `dendro-ir` 的 lowering 路径；先 SQLite P0 子集，
  再 PG/MySQL 逐步。
- 把 `sqlparser::ast::Expr` 从 `Plan`/`StatementIr` 中移除（或只留在过渡适配层）。
- 现有 slt/回归语料全绿；新路径与旧路径差分。
- 交付：lowering + 语料 + 提交（可按方言/子集拆分）。

## P4：能力表 + legalization + hint

- TOML 能力表（pg/mysql/sqlite 版本）→ `regen-caps` 生成 Rust 静态表；schema 校验。
- `Support::{Native,Exact,Lossy,Unsupported}`、`LossKind`、`MigrationPolicy`
  （Error/Silent + `max_loss`）、`MigrationReport`、hint 专用
  Native→Translated→PreserveAsComment→Drop/Error。
- 至少覆盖设计 §6.4 的代表 Op：`pg.distinct_on`、`std.upsert`、
  `mysql.on_duplicate_key_update`、`pg.returning`、`sqlite.indexed_by`、
  `mysql.index_hint`、`FILTER`、窗口 `EXCLUDE`。
- 目标发射可先做到“声明能力 + 生成目标 SQL/Unsupported”，不要求一次性覆盖全部 SQL。
- 交付：能力 TOML/生成器/legalization/policy/report/测试/提交。

## 总验收

- `cargo test -p dendro-ir -p dendro-sql` 全绿；`clippy -D warnings`；
- 每阶段 `git status` 只包含本阶段文件；
- 设计文档/PROGRESS 记录诚实状态；未完成项显式标 TODO，不静默降级。

## 执行状态（2026-11-27）

已按顺序完成并入库：

| 阶段 | 提交 | 内容 |
|---|---|---|
| P1b | `36d6e52` | Plan↔SSA 结构桥 |
| P1c-1 | `568d7f7` | `ops/std.td` + `regen-ops` |
| P1c-2 | `3e01ff6` | 核心表达式 SSA（Filter/Join/SemiJoin/Project/Sort） |
| P1c-3 | `d67ba6b` | Aggregate/Window 表达式 SSA |
| P2a | `787fbdd` | PassManager + filter order |
| P2b | `806e5bb` | IN 列表重写 |
| P2c | `2b63f5d` | eq-copy |
| P2d | `2382e6d` | pushdown |
| P3a | `759a736` | SQLite sltAST → SSA 最小前端 |
| P3b | `2cd97f3` | SQLite JOIN + DISTINCT |
| P3c | `3888590` + `eff1af3` | SQLite 聚合/GROUP BY/HAVING（含 sltAST 修复） |
| P4a | `e5d46ec` | 能力表 + regen-caps + legalize 分析 |
| P4b1 | `22f7878` | legalize_apply/drop/rename/hint |
| P4b2 | `5e7d486` | 目标 SQL 发射 + EXPLAIN MIGRATION |

已完成的能力：

- SSA 核心 + 双文本 + verifier + 定义驱动 Op 注册；
- Plan/表达式/Aggregate/Window 的 SSA 化；
- 4 条纯重写链的 SSA pass（filter order、IN、eq-copy、pushdown），均与旧链双跑差分；
- SQLite SELECT 子集前端（单表/JOIN/DISTINCT/聚合/GROUP BY/HAVING/ORDER/LIMIT），不经 sqlparser；
- 能力表/策略/报告/模块级合法化/hint 保留；查询子集 SQL 发射 + 三方言重解析测试。

仍未完成（显式边界）：

- P3d：SQLite 窗口/CTE/子查询/DML/DDL；PG/MySQL 前端；
- P2 核心侧 `rewrite_stat_prop`/`rewrite_join_order` 的 SSA 化、DCE；
- P4 的 DML/DDL/upsert/RETURNING 真实发射、`pg.distinct_on → ROW_NUMBER` / `FILTER → CASE`
  等 lossy recipe、hint 的目标语法翻译（目前 non-native hint 只能 PreserveAsComment/Drop/Error）；
- 方言本地化仅覆盖标识符引号；LIMIT/OFFSET、`||`、类型名拼写、双引号字符串仍是后续项；
- 全量 clippy 仍被 `dendro-parse` 既有 lint/用户 WIP warning 阻断（P4 阶段用
  `--no-deps` 验证本阶段 crate）。

