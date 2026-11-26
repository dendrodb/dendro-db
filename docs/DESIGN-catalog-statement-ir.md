# 设计：dendro-sql Catalog IR 与 Statement IR（值类型、实体类型建模）

> 状态：G0/G1 实施依据。来源：REQ-sql-frontend-standalone.md（R1–R8）+ 网关模式双轴
> （ERP-ARCH.md OQL 网关）+ GLM-5.4 架构评审（2026-11-25，已合并）。
> **IR v2 更新（2026-11-26）**：`Plan` 的 enum 形状与 `sqlparser::ast::Expr` 载体将由
> [DESIGN-ir-v2-ssa.md](DESIGN-ir-v2-ssa.md) 的 SSA/Op/方言分层替代；本文的 Catalog IR、
> Statement 语义、scope 证据、Effects 与两道门继续有效，迁移后作为 SSA 分析结果保留。
> 硬约束：dendro-sql 永不依赖 dendro-core；现有行为零变化（R6，G0 差分语料兜底）。

## 0. 定位与两种模式

```
模式1 网关: [PG|MySQL|SQLite SQL] → parse → AST 快门 → build_statement_ir(meta)
            → IR 门(GatePolicy) → validate(meta) → optimize/rewrite → route → emit
            → [PG|MySQL|SQLite SQL] + 搜索引擎 DSL / OLAP
模式2 内嵌: [PG|MySQL|SQLite SQL] → parse → IR → dendro-core 执行器（未来 HTAP）
```

- 连接携带 `AccessMode { ReadOnly, ReadWrite }`；只读门 25006 做读写分离与脏读路由（已落地 `access.rs`）。
- 网关对后台维持多连接；同一 IR 两种部署形态，外部引擎与 dendro 自体（columnar AP）都是 EmitTarget。
- 下游 solum 的 SQL 门面已是 dendro-sql 薄封装；`MetaProvider` 形状对齐其 provider 族
  （File/Static/Composite/SchemaMetaProvider），适配器测试放 solum 侧 CI。

## 1. Catalog IR（值类型、实体类型建模的家）

### 1.1 SqlType——判定标准不是"交集"，是三条

1. **同方言往返无损**：PG catalog 的数组/interval/inet/xml/domain/自定义类型必须能原样回去；
2. **足以支撑字面量渲染**：RowPolicy 谓词按列类型渲染（MySQL 字符串列比数字字面量 = 整表隐式转换；
   PG 枚举列要 `'ok'::mood`）；
3. **每个有损映射可指出**：`compatible(src, dst) -> Exact | Lossy(kind) | No`（G3 落表）。

```rust
#[non_exhaustive]   // 下游 match 必须带通配臂；crate 内不写通配（新增变体编译失败即检测点）
#[serde(tag = "t", rename_all = "snake_case")]
pub enum SqlType {
    Bool, Int { bits: u8, signed: bool },          // unsigned：MySQL bigint unsigned 超 i64
    Decimal { p: Option<u8>, s: Option<i8> },      // None = 未指定；PG 裸 numeric 最常见，s 可为负
    Float { bits: u8 }, Text { max: Option<u32>, padded: bool },   // padded = char(n) 补空格语义
    Bytes { max: Option<u32> }, Date, Time { tz: bool },
    Timestamp { instant: bool, precision: Option<u8> },            // instant: timestamptz / MySQL TIMESTAMP
    Interval, Json { normalized: bool },           // jsonb / MySQL JSON = true（决定 JSON 路径能否下推）
    Uuid, Enum { name: Option<String>, values: Vec<String> },
    Vector { dim: Option<u32>, elem: VectorElem }, Array { elem: Box<SqlType> },
    Other { raw: String },                         // 逃生门：inet/xml/point/domain/SQLite 任意类型名
}
```

- **Money 不进 SqlType**——amount+currency 是复合值，定义上就是 ValueType。
- serde 稳定面判定：**只承诺持久化或跨进程传输的东西**（错误码、访问裁决、required_privs、
  档案文件格式）。IR 的 serde 多数不是承诺面；纪律：`#[non_exhaustive]`、新字段一律
  `#[serde(default)]`、承诺面不出现 sqlparser 类型/HashMap/f64/usize、带数据变体统一 struct 形态
  （serde 内部 tag 对 tuple 变体运行期报错）。

### 1.2 ColumnDef / TableDef

```rust
pub struct ColumnDef { name: String, ty: SqlType, raw: Option<String>,   // raw = 物理类型原文，同方言回放
                       nullable: Nullable,   // Yes | No | Unknown（Unknown ≠ 可空）
                       default: Option<DefaultSpec>,   // Literal | Identity | AutoIncrement
                       generated: bool,               // 生成列不可写，INSERT 校验要用
                       collation: Option<String> }
pub enum Scope { Shared, SessionLocal }
pub struct TableDef { name: TableName, scope: Scope, columns: Vec<ColumnDef>,
                      primary_key: Vec<String>, indexes: Vec<IndexDef>,
                      value_types: Vec<ValueTypeBinding>, ext_fields: Vec<ExtFieldBinding> }
```

- `ext_fields` 携带扩展策略（sidecar_jsonb | new_table）——kql loomcatalog 实证扩展是 planner 元数据
  （策略驱动 JOIN 注入 + JSONB 抽取）。
- **catalog 事实带来源**：loom/Atlas 文件是声明意图，可能与库内实际结构漂移；DISTINCT 消除、
  连接消除等重写只能用 introspect 的事实。`TableDef.sources` 记 provenance（对接 solum 的 sources）。

### 1.3 ValueType 与绑定（跨列约束三层）

```rust
pub struct ValueType { name: String, fields: Vec<ValueField>, constraints: Vec<ValueConstraint> }
pub enum ValueConstraint {                  // 闭合小代数，不是任意 SQL 表达式
    NullCoupled(Vec<String>),               // 全空或全非空
    ScaleFollows { amount: String, currency: String },
    Fixed { field: String, value: Literal },
}
pub struct ValueTypeBinding { value_type: Arc<ValueType>, slots: Vec<(String, SlotRef)> }
pub enum SlotRef { Column(u32),             // TableDef.columns 下标（名字只留 catalog 配置层）
                   Ext { field: u32, path: Vec<String> },   // sidecar_jsonb 嵌套字段
                   Const(Literal) }         // 表级常量（整表单币种）
```

- **绑定槽位化**：`prefix` 与 `columns` 两个事实源会在列重命名后静默失配（fail-open）——
  `table()` 返回前已归一成显式"字段→槽位"映射，匹配精确到前缀+字段名，缺字段报错。
- 约束三层：**声明**在 ValueType.constraints（按字段名一次）；**展开**在 build 期替换槽位落
  `TableDef.checks`；**执行**为 DDL `CHECK ((amount IS NULL) = (currency IS NULL))` +
  validate 对字面量 INSERT/UPDATE 静态检查。闭合代数同时给出"各方言能否真正强制"表
  （MySQL <8.0.16 解析但忽略 CHECK → 标记 ValidateOnly 并上报）。
- validate 规则清单（逻辑类型环境是 validate 内部状态，不进 Plan 节点）：
  R1 两个 Money 运算币种槽不同且非 Const → 拒绝；R2 SUM(Money 金额列) 无常量币种约束且
  GROUP BY 无币种列 → 报出；R3 写 amount 漏 currency（非空无默认）→ 发往后端前拒绝。

## 2. Statement IR（写/DDL 入 IR）与 scope 证据

```rust
pub enum StatementPlan {
    Query(Plan),
    Insert { target: WriteTarget, columns: Vec<u32>, source: Option<Plan>, extras: InsertExtras },
    Update { targets: Vec<WriteTarget>, assignments: Vec<Assignment>, selection: Selection },
    Delete { targets: Vec<WriteTarget>, selection: Selection },
    Create { object: ObjectRef, table: Option<TableDef>, source: Option<Plan> },  // source = CTAS
    Ddl { kind: DdlKind, object: ObjectRef, captures_query: bool },   // 信封，不解释 DDL 细节
    Other { class: StatementClass },   // Unknown 在只读端点即拒绝
}
pub struct Selection { from: Plan, predicate: Option<Expr> }  // 目标表保持叶子在外侧
// as_plan() 提升进重写链；apply_plan() 形状不再是"目标在外侧的 Filter" → Err → IR 门拒绝
pub struct Effects { reads: Vec<TableRef>, writes: Vec<TableRef>,
                     creates_session_local: bool,   // 语法证据即可成立，不依赖 catalog
                     mutates_schema: bool, session_state: SessionState, returns_rows: bool }
```

- **DML 全建模**（窄而深，选择子是重写链/RowPolicy 作用面）；**DDL 只做信封**（三方言家族宽，
  全建模 = 再造解释器）。Insert 带目标列/冲突子句/RETURNING 标志（returns_rows 影响路由）。
- **scope 证据三分**：CREATE 的 scope 由**语法**决定（TEMPORARY 关键字 / `pg_temp.` / `temp.` 前缀，
  不需要 catalog）；后续引用靠**会话登记**（网关记住本会话放行过的 temp DDL）或 **catalog**；
  解析失败用三态 `ScopeRef { Shared, SessionLocal, Unknown }`——"不在 catalog"≠"不存在"
  （search_path/CTE 遮蔽/表函数），硬错误会把网关可用性绑死在 catalog 完整性上。
- Unknown 的分阶段语义：只读门拒绝（放宽需 SessionLocal 正面证据）｜RowPolicy 按名字查共享
  catalog 命中即注入｜路由不做亲和｜跨方言发射拒绝｜内嵌执行 `require_resolved()` 硬错误。
- IR 不持有 sqlparser AST——原 AST 放管线上下文与 IR 并列，内嵌模式拿到的 IR 自包含。
- `Statement` 全覆盖：crate 内不写通配臂（新增变体时门编译失败即检测点）。

## 3. 门的两段分工与安全不变量

- **AST 快门只拒不放**：只做语法能判定的事，看不见 scope 就不能授予例外；建模失败回退快门结论
  （=今天行为），但语句语法级表名命中受策略保护表时回退变拒绝。
- **同一输出类型**：快门与 IR 门都产出 `Effects`；差分语料要求两者相等；快门抽取的语法级表名集合
  ⊆ IR 解析结果（CTE 名/表函数除外）——缝隙机器可查。
- **安全不变量：SessionLocal 只放宽 DDL 门，永不放宽 RowPolicy**（DDL 门误放行有数据库兜底，
  策略误放行没人兜底）。遮蔽翻转（temp 遮蔽同名受保护表）：IR 门直接拒绝创建与受保护表同名的
  temp 表。
- `allow_session_local` 拆两格：temp DDL / temp DML（PG 拒前者允后者；MySQL 副本受 read_only/
  super_read_only/binlog_format 组合影响需实证入档案），由方言+端点类型推导，配置只做覆盖。
- **捕获查询的 DDL 是策略边界**：CREATE VIEW / 物化视图 / SECURITY DEFINER / PREPARE /
  DECLARE CURSOR / EXPLAIN ANALYZE / COPY(query) 都能包装查询换方式执行——视图包装可绕过
  RowPolicy 注入。AST 门看不见名字解析，IR 门看得见：**captures_query=true 的 DDL 进 IR 是
  G1.5 必做项**。
- **占位符身份**：`$N` 编号是文本位置，重写改变遍历顺序 → 参数静默对调。IR 里参数用符号 id，
  发射时再编号；不变量 = 发射参数顺序与原文一致或给显式重排表。
- **会话亲和**：SET/用户变量/预处理/游标/advisory lock/GET_LOCK/事务读己之写都是"留在原连接"
  的理由。IR 门输出 `Affinity` 及原因，temp 只是成员之一。

## 4. MetaProvider（骨架一次定好，内容按阶段加）

```rust
pub type MetaResult<T> = Result<T, MetaError>;   // Option 会把"不存在"和"catalog 不可用"混为 fail-open
pub trait MetaProvider: Send + Sync {
    fn epoch(&self) -> u64;                                        // 快照版本；计划缓存键带 epoch
    fn table(&self, name: &TableName) -> MetaResult<Option<Arc<TableDef>>>;
    fn tables(&self, names: &[TableName]) -> MetaResult<Vec<Option<Arc<TableDef>>>> { /* 默认逐个 */ }
    fn value_type(&self, name: &str) -> MetaResult<Option<Arc<ValueType>>> { Ok(None) }
    fn stats(&self, name: &TableName) -> MetaResult<Option<TableStats>> { Ok(None) }
    fn function(&self, name: &str) -> MetaResult<Option<FunctionMeta>> { Ok(None) }  // 挥发性：重写下推判断
}
```

- 键用归一化 `TableName`（大小写折叠/schema 限定方言相关）；返回 `Arc<TableDef>`（快照身份）；
  同一语句各阶段必须看同一 catalog 版本。会话 overlay 不进 trait（网关侧组合实现，DDL 成功后才登记）。
- ColumnID 三步走：G1 给 ColumnDef 下标身份 → bind 索引（Plan 旁路表，不改 Plan 形状，validate 消费）
  → 第一条改结构重写（new_table JOIN 注入）落地时再让表达式携带 `ColId(NonZeroU32)`，差分测试定夺。
  字符串名在别名遮蔽语句上会静默出错（`SELECT x AS y, y AS x FROM t ORDER BY x`）——正确性买点。

## 5. 物理类型映射与发射（G2/G3）

- Atlas TypeParser/TypeFormatter 是**语法映射不是语义兼容判断**：timestamptz→DATETIME 有损、
  numeric→SQLite NUMERIC 亲和大数走浮点丢精度、bytea→BLOB 64KB 上限、枚举→TEXT+CHECK 丢排序。
  跨方言需要 `compatible(src,dst)` 表 + `Result`，不许静默。
- 错误码保持方言中性：IR 层用语义变体，SQLSTATE/MySQL 码在各方言渲染层生成。
- 未重写语句的发射验收：归一化 AST 对比 + 真 PG 结果对比；跨方言能力先做只拒绝的占位 target，
  验证 `Unrepresentable` 路径。

## 6. 里程碑

- **G0 差分语料（先于一切）**：语句语料 + 分类/privs/只读裁决 golden 基线；每阶段 shadow 跑、
  零差异再切 enforce。语料含真实库 introspect 的 schema（不只 loom/Atlas 设计文件）。
- **G1 Catalog IR + validate（validate 先只记日志，统计 catalog 命中率）**：验收 = 语料所有物理类型
  `physical → SqlType → physical` 往返恒等 + serde round-trip。
- **G1.5 Statement IR + IR 门**：行为不为零（IR 门开始注入 RowPolicy 是新行为，按策略逐个开关）；
  DML 形状要拿内嵌执行器需求清单定（列映射/默认值求值/RETURNING），否则 G3 返工；
  captures_query DDL 必做。
- **G2 PG 发射**（与 G1 无依赖可并行；关键路径 G1→G1.5）→ G3 MySQL/SQLite 发射 + 能力表
  （compatible 表）→ G4 搜索/OLAP 目标 + 路由 → G5 stats 进 provider，
  rewrite_stat_prop/join_order 迁入。
- 已知成本修正：unparse 现为调试风格（全括号派生表），G2 是生产化重写而非扩展，工作量较大。

## 7. 已定边界（防漂移）

- ValueType 只进 Catalog IR 不进 Plan IR 重写（planner 消费物理列）；validate 的逻辑类型环境是其内部状态。
- draft ≠ SessionLocal：draft 是全局表三件套（textrix X13），留 BO 层；SessionLocal 只承载 SQL temp 语义。
- Money 不进 SqlType；enum 也不承载字典语义（字典是 BO 层概念，Odoo Selection 的 selection_add/ondelete
  演进面在 solum/textrix）。
- dendro-sql 不依赖 dendro-core（R1 验收持续以 `cargo tree` CI 门禁保证，待补）。

## 8. ADR：grammar 自有化与 dendro-parse（2026-11-26 定案）

**决策**：dendro-sql 承诺三家方言（PG/MySQL/SQLite）**完整解析**；透传不是产品形态。一切
SQL 过 IR，后端是带能力声明的 target，无等价实现 → 编译错误（MLIR/Calcite 模式）。基于
`.y/.yy` 规范语法文件**自生成 parser**——**goyacc/pg_query.rs 式一步到位 .rs 化**（2026-11-26
修订，覆盖初版"剥动作出通用树"方案）：`.y` 语义动作直接翻译为 Rust 动作（构造镜像上游
节点模型的 Rust AST——PG `parsenodes.h` / SQLite `Expr` / MySQL `PT_*`），LALR 表用现成
生成器产出为数据（表是纯数据，语法改动只重生成表）；`.l`/`tokenize.c` 直接翻译为 Rust
词法器。CockroachDB 对 PG `gram.y` 的 goyacc 先例证明可行。参考上游实际代码与测试语料
验证正确性。

**分层 dialect**：`dialect.{pg,my,slt}AST`（方言原始形态）→ [nanopass lowering，每 pass
消化一种糖] → `dialect.sqlstd`（标准 SQL 核心）→ [中端 nanopasses：现有重写链/validate/
policy] → `dialect.rel`（现有 Plan/Statement IR）→ `dialect.*emit`（能力表 gating，
Unrepresentable 显式报错）。

**关键技术事实**：`.y/.yy` 不自包含——语义动作与词法器必须**整体翻译**（动作 → Rust
AST 构造；不可直译子集改为构造自有节点并记 DEVIATIONS.md，如 MySQL 服务器耦合面）。
**词法器移植是最大风险点**（PG `scan.l` 语义最密），oracle 差分是唯一系统化检测手段。
已否决：中间通用语法树态（多一层 lowering、动作语义信息丢失，违背一步到位原则）。

**每方言路线**（不对称，分别决策）：
- SQLite：`parse.y`（Lemon，最小最干净）+ `tokenize.c` 移植；amalgamation 作 dev-only
  parse oracle。**P0 试点**。
- PG：`gram.y` + `scan.l` 移植；libpg_query 作 **test-only oracle**（token 流差分 +
  判定差分），不上产品依赖。
- MySQL：`sql_yacc.yy`——动作耦合服务器内部最深，预算最重；过渡期 sqlparser 按
  逐构造切换表顶 MySQL 面。

**否决记录**：pg_query importer 路线（上轮提案）否决——我们做生成器而非 importer；
vendor sqlparser 否决——语法自有化由 dendro-parse 承担，sqlparser 保留为过渡前端
（feature-gate），最终退役。

**错误码二分**：`前端不认识`（解析器缺口 → 缺口清单，是我们的 bug）≠ `后端无等价实现`
（解析成功、EmitTarget supports()=false → `Unrepresentable` 能力错误）。分开计数、分开
遥测；parse coverage % 按方言进 CI（G0 harness 扩统计维度）。

**实施**：`crates/dendro-parse`（workspace crate，dendro-sql 依赖它；它不依赖
dendro-sql——依赖箭头与 sqlparser 同向）。版本钉死：PG 16/17、MySQL 8.0/8.4、
SQLite 3.4x；升级 = 独立原子提交 + oracle 差分全绿。P0=SQLite 全链路试点 →
P1=PG → P2=MySQL，串行（共享生成器基建）。
