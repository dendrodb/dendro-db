# 设计：dendro IR v2——SSA、标准/专有分层与迁移策略

> 状态：设计草案（2026-11-26）。本文替代 `Plan` 的**形状**；`Catalog IR`、`Statement IR`
> 的语义（scope 证据、Effects、两道门、策略边界）继续有效，只是改为 SSA/Op 上的分析结果。
> 现有实现：`crates/dendro-sql/src/{plan,stmtir,catalog}.rs`；v1 仍以 `sqlparser::ast::Expr`
> 承载表达式，本文的目标之一是把这个 Rust 专用依赖从 IR 中拿掉。

## 0. 结论

1. **语法层不统一，语义层统一。** 方言 AST 保留上游形态；进入 `std` 方言后才是统一 IR。
2. **标准功能与专有特性在 Op 级分区**，不靠语句字符串、注释或 `&'static str` 区分。
3. **迁移 = legalization**：源方言 Op → 目标能力表 → 精确重写 / 有损重写 / 拒绝或静默。
4. **IR 采用 MLIR 风格 SSA**：Value 单定义、Block 参数（不用 phi）、Region 嵌套、
   Op 注册表、PassManager、Verifier、稳定文本格式。参考 MLIR/LLVM 的形式，不引入 MLIR 依赖。
5. **默认严格。** `Silent` 只允许丢弃声明为“可丢弃”的元数据/提示；语义性不支持默认报错，
   除非显式允许 semantic loss——否则“静默”会变成静默错译。

## 1. 设计原则

- **不丢信息**：源方言专有 Op 在 IR 里保留到 legalization 阶段，不在 lowering 时猜。
- **能力外置**：Op 不硬编码“目标支持/不支持”；`TargetProfile + CapabilityTable` 决定。
- **可解释**：每个被降级/丢弃/拒绝的 Op 都带 source span、origin、原因，进入 `MigrationReport`。
- **可验证**：SSA 支配关系、类型/关系 schema、effect 顺序、符号解析、占位符身份都有 verifier。
- **可差分**：v1 `Plan` 与 v2 SSA 在迁移期双向转换，现有语料/结果集/文本 golden 护航。
- **不重造 MLIR**：只实现 SQL 需要的子集；不引入 C++ MLIR、不做通用编译器基础设施。

## 2. 分层与管线

```text
SQL text
  │  dialect parser（Turso / TiDB / PG / ...）
  ▼
dialect AST（pgAST / myAST / sltAST；保留上游形态）
  │  dialect lowering（AST → SSA，专有语法落 dialect Op）
  ▼
source-dialect SSA module
  │  std canonicalize（SSA 重写；把可移植 Op 归一到 std）
  ▼
std SSA module
  │  analyze：Effects / scope / RowPolicy / validate
  │  legalize（TargetProfile + CapabilityTable + MigrationPolicy）
  ▼
target SSA module
  │  target emit（SQL 文本 / dendro 执行器 / columnar）
  ▼
IR / SQL / 执行计划
```

两种部署形态不变：

- **网关**：源 SQL → IR → target SQL（PG/MySQL/SQLite）+ 搜索 DSL；
- **内嵌**：源 SQL → IR → dendro-core 执行器（未来 HTAP）。

## 3. SSA 数据模型

### 3.1 容器

```rust
pub struct Module {
    pub ctx: Context,          // dialect/type/attr 注册与 interning
    pub body: Region,
}

pub struct Region { pub blocks: Vec<Block> }

pub struct Block {
    /// 跨块传递的值：递归 CTE 的迭代状态、过程化 SQL 的循环变量。
    pub args: Vec<ValueId>,
    pub ops: Vec<OpId>,
    /// 终结符：std.yield / std.return / std.br / std.cond_br
    pub terminator: OpId,
}

pub struct Operation {
    pub name: OpName,          // "std.filter" / "mysql.on_duplicate_key_update"
    pub operands: Vec<ValueId>,
    pub results: Vec<ValueId>,
    pub attrs: AttrMap,
    pub regions: Vec<Region>,
    pub span: Span,            // 源位置，诊断用
}

pub struct Value {
    pub ty: Type,
    pub def: OpId,             // 单定义
    pub index: u32,            // 第几个 result
}
```

- ID 存 arena（`Vec` + newtype），不把树塞进 `Box`；重写只改 use/def，不移动节点。
- **不用 phi**：跨块用 Block 参数；这是 MLIR 的选择，也比 phi 更适合 SQL 的 region/CTE。
- Op 是动态的（`OpName + AttrMap`），但由 std/方言 typed builder 封装，避免一个无限膨胀的 enum。

### 3.2 类型

```rust
pub enum Type {
    Rel(RelType),              // 关系（表/子查询/CTE/集合运算结果）
    Col(SqlType),              // 关系中的一列（SSA 值）
    Scalar(SqlType),           // 常量/表达式标量
    Table(TableType),          // 表符号（DDL/DML 目标）
    Tuple(Vec<Type>),          // 函数多返回值 / 行值
    Token,                     // effect token（DDL/DML/会话）
}

pub struct RelType { pub columns: Vec<ColumnType> }
pub struct ColumnType {
    pub name: String,
    pub ty: SqlType,           // 复用 Catalog IR 的 SqlType
    pub nullable: Nullable,
}

pub struct TableType { pub name: TableName, pub scope: Scope }
```

`SqlType` 继续用 Catalog IR 的语义类型（`Int{bits,signed}`、`Decimal{p,s}`、`Other{raw}`…），
不在 IR 层重复造一套类型。

### 3.3 SQL 的 SSA 语义

- 每个关系 Op 的结果是一个 `!rel<...>` Value；每个标量表达式也是一个 SSA Value。
- 取列：`std.field %rel, "id" : !col<i64>`（或列下标；名字只用于诊断/发射）。
- `SELECT`：`std.project`；`WHERE`：`std.filter`；`GROUP BY`：`std.aggregate`；
  `HAVING`：聚合后的 `std.filter`；`ORDER BY`：`std.sort`；`LIMIT`：`std.limit`；
  `UNION`：`std.setop`。
- 子查询：`std.subquery` 带 Region；**相关子查询把外层 Value 作为 region 的显式操作数/
  block 参数**，不靠隐式捕获——这是支配关系可验证的前提。
- CTE：`std.cte` 返回一个 Value，多次引用共享同一个 SSA 值（天然 CSE）；
  递归 CTE 用 Region + Block 参数表达不动点：
  ```text
  %r = std.recursive_cte(%base, %step) {
    ^base: ...
    ^step(%prev: !rel<...>): ...
  }
  ```
- DML：`std.insert` / `std.update` / `std.delete` 消费 relation，返回
  `!token` 或 `!rel<...>`（RETURNING）；写 Op 之间用 token 显式串行化。
- DDL：`std.create_table` 等只覆盖可移植子集；方言特有 DDL 用 `pg.ddl` / `mysql.ddl` /
  `sqlite.ddl` 信封，legalization 决定能否翻译。**不把三方言 DDL 全建模成巨型 enum。**

### 3.4 文本格式（可读、可 golden）

```text
module {
  func @q(%t: !table<users>) -> !rel<id: i64, name: text> {
    %0 = std.scan %t : !rel<id: i64, name: text>
    %1 = std.field %0, "id" : !col<i64>
    %2 = std.const 10 : !i64
    %3 = std.gt %1, %2 : !bool
    %4 = std.filter %0, %3 : !rel<id: i64, name: text>
    std.return %4
  }
}
```

文本格式第一优先是**稳定、可 diff、可 round-trip**；不追求和 SQL 文本同形。

## 4. Dialect 与 Op 注册

```rust
pub struct OpInfo {
    pub name: OpName,              // "std.filter"
    pub operands: &'static [Operand],
    pub results: &'static [Result],
    pub traits: &'static [Trait],  // Pure / Effectful / Region / Terminator / Symbol
    pub portability: Portability,
}

pub enum Portability {
    Standard,          // 标准 SQL 核心；所有 target 必须能表达或明确 Unsupported
    Portable,          // 非标准但常见，可由 std 或目标方言精确降级
    Dialect(DialectId),// 仅源方言有意义，必须经 legalization
    Internal,          // 只存在于优化/执行内部，不直接发射
}
```

- `std`：`scan/filter/project/join/aggregate/window/sort/limit/setop/cte/recursive_cte/
  insert/update/delete/create_table/cast/...`。
- `pg`：`distinct_on`、`returning`、`advisory_lock`、`copy`、`operator_class`、
  `tablesample`、`array`/`range` 专有形态等。
- `mysql`：`on_duplicate_key_update`、`straight_join`、`index_hint`、`optimizer_hint`、
  `sql_calc_found_rows`、`partition_clause`、`auto_increment` 专有形态等。
- `sqlite`：`indexed_by`、`or_conflict`、`without_rowid`、`strict`、`pragma` 等。

**origin 属性**：任何被归一到 `std` 的 Op 保留 `origin = "mysql.on_duplicate_key_update"` +
source span，迁移报告和错误消息据此定位，不丢来源。

## 5. 标准功能 vs 专有特性

不是按“整条语句”分，而是按 **Op/Attribute** 分：

| 形态 | 例子 | 归类 |
|---|---|---|
| 标准核心 | `SELECT/FROM/WHERE/GROUP BY/HAVING/ORDER BY`、`INNER/LEFT JOIN`、`CASE`、`CAST` | `std` |
| 标准可选/常见 | `WITH`、窗口函数、`MERGE`、`FETCH FIRST` | `std`/`Portable` |
| 方言语法 | `LIMIT`（非标准但常见）、`DISTINCT ON`（PG）、`ON DUPLICATE KEY`（MySQL）、`INDEXED BY`（SQLite） | `Portable`/`Dialect` |
| 元数据/提示 | `ENGINE=InnoDB`、`ALGORITHM=INPLACE`、`INDEX USING BTREE`、optimizer hint、`COMMENT` | `Droppable(MetadataOnly/PerformanceOnly)` |
| 纯方言语义 | `RETURNING`（MySQL 无）、窗口 frame `EXCLUDE`（MySQL 8 无）、PG 数组/range、`COPY` | `Dialect`，通常 `Unsupported` 或 `Lossy` |

原则：**能进 `std` 的绝不留在方言 Op；只有语义确实依赖方言的才保留。** `std` 也要版本化
（`std@1`），标准可选特性由 target 能力表决定。

## 6. 能力表、迁移策略与 Silent 的边界

### 6.1 能力表

```rust
pub struct TargetProfile {
    pub dialect: DialectId,      // pg/mysql/sqlite
    pub version: Version,        // 16 / 8.0 / 3.50
    pub caps: CapabilitySet,
}

pub enum Support {
    Native,
    Exact(LoweringId),                    // 精确重写
    Lossy(LoweringId, LossKind),          // 有损重写，必须声明损失
    Unsupported,
}

pub enum LossKind {
    MetadataOnly,       // 丢注释/引擎/算法/提示
    PerformanceOnly,    // 语义不变，可能变慢
    SemanticsChanged,   // 结果可能不同——默认禁止
    DataLoss,           // 可能丢数据——默认禁止
}
```

`LossKind` 有严格偏序：`MetadataOnly < PerformanceOnly < SemanticsChanged < DataLoss`；
`max_loss` 取上界。`Droppable` 是 Op/属性上的显式标记（例如 index hint、`INDEXED BY`、
`ENGINE=...`），只有 `Droppable` 才能在 `Silent` 策略下被删除。

能力表是**每 target + 版本**的数据（编译期静态表，或 regen 生成的 Rust 表；不做运行期 IO）。

### 6.2 策略

```rust
pub enum OnIncompatible { Error, Silent }

pub struct MigrationPolicy {
    pub on_incompatible: OnIncompatible,
    /// 允许的损失上限；默认 MetadataOnly。
    pub max_loss: LossKind,
    /// 显式允许语义变化（危险开关；默认 false）。
    pub allow_semantic_loss: bool,
    /// 是否保留原始 SQL 片段用于诊断。
    pub keep_origin: bool,
}
```

Legalization 顺序（尽最大可能兼容）：

1. target 原生支持 → `Native`；
2. 精确重写到 `std`/target → `Exact`；
3. 有损重写，且 `loss <= max_loss` → `Lossy`；
4. 仍不支持：
   - `Error`：编译错误，带 source span、Op、target、原因；
   - `Silent`：**只允许丢弃 `Droppable` 的 Op/属性**（元数据、提示、性能开关）；
     语义性 Op 即使 `Silent` 也报错，除非 `allow_semantic_loss=true` 且显式接受损失。

**Silent 不是“静默错译”**：它表示“不向用户报错，但该特性被删除/降级”，并且必须进入
`MigrationReport.dropped/lossy` 与遥测。这样既满足“可选静默”，又不会让权限/数据语义
在无提示的情况下改变。

### 6.3 报告

```rust
pub struct MigrationReport {
    pub exact: Vec<MigrationStep>,
    pub lossy: Vec<MigrationStep>,   // 含 LossKind
    pub dropped: Vec<MigrationStep>, // 仅 Droppable
    pub errors: Vec<MigrationError>,
}
```

网关可把 `dropped/lossy` 作为告警返回；内嵌执行器可把 `errors` 变成硬失败。
`EXPLAIN MIGRATION` 可直接打印该报告。

### 6.4 典型映射

| 源 Op | 目标 | 策略 |
|---|---|---|
| `pg.distinct_on(keys, order)` | MySQL | 改写成 `ROW_NUMBER() OVER (PARTITION BY keys ORDER BY order)=1`；ORDER BY 前缀不匹配时 `SemanticsChanged` |
| `mysql.on_duplicate_key_update` | PG/SQLite | 转 `std.upsert` + `ON CONFLICT`；无唯一键证据 → `Unsupported` |
| `std.upsert` | MySQL | 转 `ON DUPLICATE KEY UPDATE`；冲突目标不可表达时 `Lossy(SemanticsChanged)`/拒绝 |
| `pg.returning` | MySQL 8.0 | 原生不支持；`Unsupported`（不要伪造一条 SELECT 冒充 DML 返回） |
| `sqlite.indexed_by` | PG/MySQL | `Droppable(PerformanceOnly)`；Silent 可丢弃 |
| `mysql.index_hint` / optimizer hint | 任意 | `Droppable(PerformanceOnly)`；Silent 可丢弃 |
| `pg::cast` | 任意 | `std.cast`；`Exact` |
| `FILTER (WHERE ...)` | 无 FILTER 的 target | 改写成聚合内 `CASE`；`Exact` |
| 窗口 frame `EXCLUDE` | MySQL 8 | `Unsupported`；不能静默改成无 EXCLUDE |
| PG 数组 / range | MySQL | JSON/字符串近似只能标 `Lossy(SemanticsChanged)`；默认拒绝 |

## 7. 现有 IR 的迁移路径

v1 现状：`Plan` enum + `StatementIr` + `sqlparser::ast::Expr`；重写链是 `&mut Plan` 的就地重写；
文本 `dendro.ir v1` 用于打印/compare。v2 分阶段替换，**不一次性重写**：

- **P0（设计/盘点）**：本文 + 现有 `Plan` 全部变体到 std Op 的映射表；target 能力表初稿。
- **P1（核心 SSA）**：`Module/Region/Block/Operation/Value`、std dialect、builder、verifier、
  文本 printer/parser；实现 `Plan -> SSA -> Plan` 双向转换，现有 21+ 测试与 golden 全绿。
- **P2（重写链迁移）**：`optimize.rs` 的 6 条链逐条改成 SSA pass；新旧双跑，计划文本/结果集
  差分；通过后再切默认。
- **P3（前端接入）**：`dendro-parse` 方言 AST 降级到 SSA；把 `sqlparser::ast::Expr` 从 IR
  里移除，定义 `std.expr` 家族（常量/列引用/算术/比较/函数/子查询/CASE/CAST/窗口）。
- **P4（legalization/emit）**：能力表 + `MigrationPolicy` + `MigrationReport`；PG/MySQL/SQLite
  发射逐个落地；`Unrepresentable` 与 `FrontendUnknown` 分开计数。
- **P5（收口）**：`Plan`/`StatementIr` 变兼容 facade 或删除；Catalog/scope/Effects/门语义
  作为 SSA 分析 pass 保留；验证账本更新。

迁移期的硬约束：

- 现有行为零变化（R6）；每阶段 shadow 跑，差分零差异再切；
- `Effects`/scope/RowPolicy 的语义不因 SSA 化而改变；
- 旧文本 golden 保留，直到新 printer 有等价基准；
- 任何 “silent drop” 必须在差分/报告中可见。

## 8. 不变量与验证

- **SSA**：每个 Value 单定义；使用受支配；跨 region 捕获显式；Block 参数覆盖所有跨块边。
- **类型**：relation schema 与 field/project 输出一致；join 两侧 schema 可合并；
  setop 两侧列数/类型兼容。
- **Effects**：DDL/DML 经 token 串行；读/写/锁/会话 effect 不因重写丢失；
  RowPolicy 注入点可定位、可逆。
- **占位符**：符号 ID，不在 IR 中用 `$1` 文本位置；发射时再编号。
- **确定性**：Op/Value 编号与 printer 稳定；同输入同输出。
- **验证手段**：verifier 单测；SSA↔Plan round-trip；现有 slt/结果集差分；属性测试
  （rewrite 前后语义等价/包含）；golden 文本；必要时对 effect 顺序做 TLA+ 小模型。

## 9. 风险与边界

- **SSA 对 SQL 不是零成本**：列/schema 建模比标量 SSA 难；先把 `RelType/ColumnType` 做对，
  不要急着做花哨优化。
- **方言 Op 会膨胀**：所有专有 Op 必须注册 + 能力表 + 测试，禁止用字符串属性打补丁。
- **Silent 是危险开关**：默认 Error；Silent 只对 `Droppable` 生效；语义损失需显式开关。
- **迁移成本**：v1 重写链是就地 `&mut Plan`，v2 是 use/def 重写；P2 必须双跑差分，不能
  直接删除旧路径。
- **非目标**：不引入 C++ MLIR；不做完整过程化 SQL/存储过程（先留 Region/Block 扩展位）；
  不在本期做 cost-based optimizer；不承诺所有方言 DDL 全建模。

## 10. 待定决策

1. SSA 核心放 `crates/dendro-ir`（独立纯 crate）还是 `dendro-sql/src/ir/` 起步？
2. 文本格式用 MLIR-like 自定义语法，还是 S-expression（更易 parse）？
3. 能力表用 Rust 静态表 / TOML→build.rs 生成 / regen 生成？必须保持无运行期 IO。
4. `Silent` 的默认 `max_loss` 是否就是 `MetadataOnly`，`PerformanceOnly` 是否也要显式开启？
5. 是否评估 `pliron` 等 Rust MLIR-like 框架，还是自研最小 SSA（建议自研，依赖可控）。
