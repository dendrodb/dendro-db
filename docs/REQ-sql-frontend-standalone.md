# 需求:SQL 前端(parse / plan / rewrite)独立化为可复用模块

> 来源:鉴权基座项目(~/src.rbac/docs/authz-service-design.md)对 dendro 的组件需求。
> 提出日期:2026-09-28。状态:需求草案,待评审。
> 性质:纯库边界重构 + API 面定义;**行为零变化**为硬性约束。

## 1. 背景与动机

鉴权基座需要一个"SQL 解析 → IR → 重写"的独立库:在编译管线中对计划树做权限谓词注入(参照 EdgeDB access policy 的类型级 rewrite),再将产物交还执行。dendro 已具备完整实现(parse_batch / build_plan / 6 条重写链 / 文本 IR),独立化可避免重复实现,且**权限注入挂点本身最终也要在 dendro 内落地**——同一份代码,两种消费方式(dendro-server 内嵌 / 外部 crate 复用)。

## 2. 现状事实(调研:2026-09-28,只读)

- 代码全部在 **dendro-core** 内;workspace 依赖方向为 columnar/pgwire/mywire/server → core(core 是叶子)。待独立化代码:`sql/mod.rs`、`sql/scan/`、`sql/expr.rs`、`sql/scalar.rs`、`sql/optimize.rs`、`sql/shapecache.rs`、`sql/dialect.rs`、`sql/privs.rs`、`ir/`(plan.rs / canonical.rs / text.rs / unparse.rs)。sqlparser = 0.62 + visitor。
- **纯度现状良好**:`parse_batch` 仅依赖 `&str + SqlDialect`(sql/mod.rs:59);`build_plan(&Query) -> Result<Plan>` 本身是纯函数(ir/plan.rs:262),模块级 `use engine::{Database, Session}`(plan.rs:15)仅服务 `db_schema_lookup` 闭包(plan.rs:840)与 `print_plan`。
- **伪纯点**:`lower_subqueries(db, sess, ..., snapshot)`(sql/scan/mod.rs:172)在计划期把非相关子查询**求值成常量**——独立化必须拆出或参数化为求值回调。
- **重写链**:6 条中 4 条纯(`&mut Plan` 就地);`rewrite_stat_prop` / `rewrite_join_order` 仅为一处统计查表依赖 `(db, sess)`(optimize.rs:1071 `resolve_table`)。`db_schema_lookup` 已是"返回闭包"形态,倒置成本低。
- **privs**:`required_privs` 是纯 AST 走查(privs.rs:61);`enforce` 需要 `sess.user` / `sess.branch` / manifest views(privs.rs:157/45/174/232)——半纯。
- **序列化**:`Plan` 无 serde(plan.rs:66);有自研文本 IR "dendro.ir v1" 双向(print_plan/parse_plan)+ canonical 保范。计划缓存缓存的是 AST 而非 Plan(sql/mod.rs:170)。
- **对外 API 几乎为零**:`parse_batch`/`exec_statement` 为 `pub(crate)`;公开入口仅 `parse_only`(返回 Debug 串,sql/mod.rs:43)。lib.rs 只 re-export engine/error/types。
- **perf 埋点**遍布管线,独立化时需可空。
- 无现成 IO-free crate 当模板;最近的纯逻辑岛:`ir/`、`format/`、`sql/scalar.rs`+`sql/expr.rs`。

## 3. 需求条目

### R1 新 crate(建议名 `dendro-sql` 或 `dendro-frontend`)
纯逻辑、无 IO、不依赖 engine/objstore/pgwire。内容:解析封装(双方言)、`Plan` IR、重写链、文本 IR(print/parse/canonical/unparse)、`required_privs` 纯走查。
验收:cargo tree 中该 crate 不出现 engine/objstore/metrics 依赖;`cargo test -p <new>` 独立通过。

### R2 依赖倒置
- schema/统计查找参数化为闭包或 trait(沿用 `db_schema_lookup` 形态:`&dyn Fn(&str) -> Option<TableMeta>`);
- 计划期子查询求值拆为可选回调;独立化场景默认行为 = 拒绝(与相关子查询一致的诚实拒绝);
- perf 埋点可空(feature gate 或 no-op trait 默认实现)。
验收:dendro-core 经由该 crate 复用同一实现,而非 fork 两份。

### R3 稳定 API 面(对外承诺)
`parse_batch`、`build_plan`、重写链(单条可独立调用 + 默认管线)、`print_plan`/`parse_plan`、`required_privs`、权限注入 hook(见 R4)。API 面写进 crate 文档并跟随语义版本。
验收:外部示例(crate 的 examples/)演示"parse → 注入谓词 → 重写 → unparse"全流程。

### R4 权限注入挂点(本需求的核心动机)
- 公开"build_plan 之后、重写链之前"的计划树走查/注入 API(visitor 或 hook),支持对 `Plan::Scan` 包 Filter;
- **定义快路径共存契约**:`try_point_early`/`try_range_early`/`try_arrow_global_agg`(scan/mod.rs:186-200)在存在注入时必须禁用或内联同一谓词——契约写成文档 + 测试;
- 注入谓词须能被 `rewrite_pushdown` 正常搬运(注入点在重写链之前,形态须符合下推前提)。
验收:差分测试——"注入前后结果集 ⊆ 关系"对全部表引用形态(含快路径、视图递归、INSERT..SELECT)成立。

### R5 序列化稳定面
`Plan` 增加 serde(推荐)或将 "dendro.ir" 文本格式正式版本化(v1 冻结 + 变更纪律),供外部编译器缓存/传递编译产物。
验收:serde round-trip 或文本 IR 双向 round-trip 的属性测试。

### R6 行为零变化(硬性)
dendro 现有全部测试 + 10 个 slt 文件 + clippy -D warnings 保持全绿;SQL 行为以差分测试兜底(重构前后同输入同输出,含计划文本)。
验收:verify.sh 全链路绿;差分 harness 入库成为永久检测机制(对齐 AGENTS.md §3 纪律)。

### R7 性能零回退
重写链保持就地 `&mut Plan` 语义;独立 crate 边界不得引入计划树额外深拷贝;热路径(sql/mod.rs 解析→计划)bench 对比基线。
验收:benches/ 相关基准 A/B 无统计显著回退。

### R8 后端无关性:IR → PostgreSQL SQL 发射(2026-09-28 增补)
动机:客户侧部署形态 = **dendro 查询层作 proxy、执行下推到客户既有 PostgreSQL**(鉴权基座设计文档 §8)。要求:
- 计划 IR 到执行后端的代码生成可插拔,至少两个后端:dendro 原生执行器(现有)、**PG 方言 SQL 发射**(以 `ir/unparse.rs` 为基础扩展为完整、方言正确的 SQL 生成);
- **下推保真**:注入的权限谓词(含子查询/CTE/半连接形态)须能完整翻译为 PG SQL,不被拉回 proxy 行式过滤;不能下推的形态要在编译期显式报错而非静默退化;
- **sargable 检查**:对注入谓词做"可否用索引"的静态 lint(不在列上包函数等),结果进编译诊断;
- 本期只需读路径(SELECT);写路径下推另行立项。
验收:差分测试——同一注入后计划,dendro 原生执行结果 == PG 后端执行结果(同数据集);下推失败时编译器报错(非静默)的用例覆盖。

## 4. 非目标(本期不做)

- 不动执行器、协议层(pgwire/mywire)、存储;
- 不做 WASM UDF、不做新 SQL 特性;
- 不实现权限语义本身(那是鉴权基座项目的事;本需求只交付"可注入、可复用的前端")。
- R8 仅含读路径(SELECT)下推;写路径下推、多后端联邦(MySQL 等)另行立项。

## 5. 里程碑建议

- **M1 纯移动 + 依赖倒置**:新 crate 落地,R1/R2/R6 绿;
- **M2 API 面 + 注入 hook**:R3/R4,含快路径共存契约与差分 harness;
- **M3 序列化稳定面 + 文档**:R5/R7,API 文档与版本纪律;
- **M4 PG 后端发射**:R8,可独立排期(是 proxy 部署形态的前置)。

## 6. 流程约束(对齐本仓库 AGENTS.md)

- 原子提交(移动 / 倒置 / hook / 文档分开),中文 conventional commits;
- code review agent 先行(重点:快路径绕过面、闭包倒置的生命周期);形式化跟进在后;
- 每类新发现问题落永久检测机制,登记 docs/VERIFICATION.md(账本补建可与 M1 同行,见 TASK.md:353 既有债务)。
