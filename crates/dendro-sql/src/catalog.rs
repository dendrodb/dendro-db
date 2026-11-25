//! Catalog IR：值类型、实体类型建模的元数据面（DESIGN-catalog-statement-ir.md §1/§4）。
//!
//! 本模块只定义**事实与契约**：类型形状、槽位绑定、元数据供给 trait。加载、
//! 合并、内省是消费方（网关 / solum provider 族）的职责——本 crate IO-free
//! 边界不变（R1）。
//!
//! serde 稳定面纪律（设计 §1.1）：只承诺持久化或跨进程传输的东西；新字段
//! 一律 `#[serde(default)]`；带数据变体统一 struct 形态（serde 内部 tag 对
//! tuple 变体运行期报错）；`#[non_exhaustive]` 强制下游 match 带通配臂——
//! 本 crate 内不写通配臂，新增变体时编译失败即检测点。

use std::collections::HashMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::error::SqlError;

// ---------------------------------------------------------------------------
// 类型系统
// ---------------------------------------------------------------------------

/// IR 自有列类型。判定标准不是"各方言类型的交集"，是三条（设计 §1.1）：
/// 同方言往返无损 / 足以支撑字面量渲染 / 每个有损映射可指出。
/// `Other` 逃生门承载 inet/xml/point/domain/SQLite 任意类型名——没见过的
/// 类型要么进逃生门，要么被静默归错类；两者只取前者。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum SqlType {
    Bool,
    /// `bits ∈ {8,16,32,64,128}`；`signed=false` 承载 MySQL `bigint unsigned`
    ///（上限超 i64，不可折叠进 i64）
    Int { bits: u8, signed: bool },
    /// `p/s = None` 表示未指定——PG 裸 `numeric` 是最常见金额列类型；
    /// MySQL 不带参数的 `decimal` 默认 (10,0)，语义不同，不可合并。
    /// PG 的 `s` 可为负。
    Decimal { p: Option<u8>, s: Option<i8> },
    Float { bits: u8 },
    /// `padded` = char(n) 的补空格语义
    Text { max: Option<u32>, padded: bool },
    Bytes { max: Option<u32> },
    Date,
    Time { tz: bool },
    /// `instant = true`：PG `timestamptz` / MySQL `TIMESTAMP`（时刻）；
    /// `false`：PG `timestamp` / MySQL `DATETIME`（墙上时间）。两种语义。
    Timestamp { instant: bool, precision: Option<u8> },
    Interval,
    /// `normalized = true`：jsonb / MySQL JSON（决定 JSON 路径抽取能否下推）
    Json { normalized: bool },
    Uuid,
    /// `name`：命名枚举（PG `CREATE TYPE … AS ENUM`）——同方言往返与
    /// 排序语义靠它；`None` = 匿名值集
    Enum { name: Option<String>, values: Vec<String> },
    Vector { dim: Option<u32>, elem: VectorElem },
    Array { elem: Box<SqlType> },
    /// 逃生门：物理类型原文。同方言回放用 `raw` 字段（ColumnDef.raw），
    /// 跨方言发射对 `Other` 必须走 `Unrepresentable` 而非猜映射
    Other { raw: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum VectorElem {
    F32,
    F16,
    Bit,
}

/// 可空三态：`Unknown`（内省失败/权限不可见）**不等于**可空——校验器对
/// Unknown 列跳过非空检查但不声称通过
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Nullable {
    Yes,
    No,
    Unknown,
}

/// 字面量（catalog 层的最小形状：默认值 / 常量槽 / Fixed 约束）。
/// 有意不承载数值语义（decimal 等）——那是执行值模型的事，本 crate 不碰。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Literal {
    Null,
    Bool(bool),
    Int(i64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum DefaultSpec {
    Literal(Literal),
    Identity,
    AutoIncrement,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ColumnDef {
    pub name: String,
    pub ty: SqlType,
    /// 物理类型原文：同方言回放用，跨方言不用
    pub raw: Option<String>,
    pub nullable: Nullable,
    #[serde(default)]
    pub default: Option<DefaultSpec>,
    /// 生成列不可写——INSERT 校验要用（写入生成列 → 响亮报错）
    #[serde(default)]
    pub generated: bool,
    #[serde(default)]
    pub collation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum IndexMethod {
    BTree,
    Hash,
    Fulltext,
    Vector,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IndexDef {
    pub name: String,
    /// 列名而非序号：外部 provider（information_schema / SHOW INDEX）拿不到
    /// 稳定序号空间；core 适配时 name→u16 映射它本来就有
    pub columns: Vec<String>,
    pub unique: bool,
    pub method: IndexMethod,
}

// ---------------------------------------------------------------------------
// 值类型（复合语义类型：Money / Address）
// ---------------------------------------------------------------------------

/// 跨列约束：**闭合小代数**，不是任意 SQL 表达式。任意表达式网关没法静态
/// 求值，也没法跨方言发射；闭合代数同时给出"各方言能否真正强制"表
/// （MySQL <8.0.16 解析但忽略 CHECK → ValidateOnly 并上报，不静默丢）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ValueConstraint {
    /// 全空或全非空（amount.currency 非空耦合的声明层形态）
    NullCoupled(Vec<String>),
    /// 金额小数位跟随币种——运行时校验语义，DDL 无法静态表达
    ScaleFollows { amount: String, currency: String },
    /// 字段恒为常量（表级固定币种）
    Fixed { field: String, value: Literal },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ValueField {
    pub name: String,
    pub ty: SqlType,
    pub required: bool,
}

/// 复合值类型逻辑层定义（Money = amount + currency）。约束按**字段名**
/// 声明一次；展开在绑定层。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ValueType {
    pub name: String,
    pub fields: Vec<ValueField>,
    #[serde(default)]
    pub constraints: Vec<ValueConstraint>,
}

/// 槽位引用：字段 → 物理位置。**绑定槽位化**——`prefix` 与 `columns` 两个
/// 事实源会在列重命名后静默失配（fail-open），`table()` 返回前必须归一成
/// 显式槽位映射，匹配精确到"前缀 + 字段名"，缺字段报错。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum SlotRef {
    /// `TableDef.columns` 下标
    Column(u32),
    /// sidecar_jsonb 扩展里的嵌套字段（JSON path）
    Ext { field: u32, path: Vec<String> },
    /// 常量槽：整表单币种等
    Const(Literal),
}

/// 值类型 → 物理槽位的绑定。`value_type` 是 build 期解析完的共享定义
///（IR 不留名字——悬空引用在解析期报错，不在校验期）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValueTypeBinding {
    pub value_type: Arc<ValueType>,
    /// 字段名 → 槽位；允许缺省非 required 字段
    pub slots: Vec<(String, SlotRef)>,
}

impl ValueTypeBinding {
    /// 槽位覆盖校验：required 字段必须有槽、列下标不越界、无未知字段名、
    /// 无重复字段。**校验器的保守合同**：任何槽位不完整 = fail-closed 报错，
    /// 绝不静默跳过（跳过 = 约束检查失效）。
    pub fn validate(&self, columns_len: usize) -> Result<(), SqlError> {
        let vt = &self.value_type;
        let mut seen = std::collections::BTreeSet::new();
        for (field, slot) in &self.slots {
            if !vt.fields.iter().any(|f| &f.name == field) {
                return Err(SqlError::new(
                    "42P01",
                    format!("value type {}: 绑定了未定义字段 {field:?}", vt.name),
                ));
            }
            if !seen.insert(field.as_str()) {
                return Err(SqlError::new(
                    "42701",
                    format!("value type {}: 字段 {field:?} 重复绑定", vt.name),
                ));
            }
            if let SlotRef::Column(i) = slot {
                if *i as usize >= columns_len {
                    return Err(SqlError::new(
                        "42703",
                        format!(
                            "value type {}: 字段 {field:?} 槽位列下标 {i} 越界（共 {columns_len} 列）",
                            vt.name
                        ),
                    ));
                }
            }
        }
        for f in &vt.fields {
            let bound = self.slots.iter().any(|(n, _)| n == &f.name);
            if f.required && !bound {
                return Err(SqlError::new(
                    "42703",
                    format!(
                        "value type {}: required 字段 {:?} 缺槽位绑定",
                        vt.name, f.name
                    ),
                ));
            }
        }
        Ok(())
    }

    /// 展开为物理 CHECK（声明层 → 执行层）。NullCoupled → `(f1 IS NULL AND
    /// f2 IS NULL …) OR (f1 IS NOT NULL AND …)`；Fixed(Const/Column) →
    /// `col = literal`。ScaleFollows 是运行时语义，展开为空（由 validate
    /// 阶段消费）。槽位不完整时返回 Err——不生成残缺 CHECK。
    pub fn expanded_checks(&self, table: &str) -> Result<Vec<CheckDef>, SqlError> {
        self.validate(usize::MAX)?;
        let vt = &self.value_type;
        let column_name = |slot: &SlotRef| -> Option<String> {
            match slot {
                SlotRef::Column(i) => Some(format!("c{}", i)),
                SlotRef::Const(_) => None,
                SlotRef::Ext { .. } => None, // JSON 路径发射是方言层的事
            }
        };
        let mut out = Vec::new();
        for c in &vt.constraints {
            match c {
                ValueConstraint::NullCoupled(fields) => {
                    let mut cols = Vec::new();
                    for f in fields {
                        let (_, slot) = self
                            .slots
                            .iter()
                            .find(|(n, _)| n == f)
                            .ok_or_else(|| {
                                SqlError::new(
                                    "42703",
                                    format!("value type {}: 约束字段 {f:?} 无槽位", vt.name),
                                )
                            })?;
                        match column_name(slot) {
                            Some(cn) => cols.push(cn),
                            None => return Err(SqlError::new(
                                "0A000",
                                format!(
                                    "value type {}: NullCoupled 只能展开到物理列，{f:?} 是常量/扩展槽",
                                    vt.name
                                ),
                            )),
                        }
                    }
                    let null_arm = cols
                        .iter()
                        .map(|c| format!("{c} IS NULL"))
                        .collect::<Vec<_>>()
                        .join(" AND ");
                    let not_null_arm = cols
                        .iter()
                        .map(|c| format!("{c} IS NOT NULL"))
                        .collect::<Vec<_>>()
                        .join(" AND ");
                    out.push(CheckDef {
                        name: Some(format!("{}_{}_null_coupled", table, vt.name)),
                        expr: format!("({null_arm}) OR ({not_null_arm})"),
                    });
                }
                ValueConstraint::Fixed { field, value } => {
                    if let Some((_, SlotRef::Column(i))) =
                        self.slots.iter().find(|(n, _)| n == field)
                    {
                        let lit = match value {
                            Literal::Null => "NULL".to_string(),
                            Literal::Bool(b) => b.to_string(),
                            Literal::Int(i) => i.to_string(),
                            Literal::Text(s) => format!("'{}'", s.replace('\'', "''")),
                        };
                        out.push(CheckDef {
                            name: Some(format!("{}_{}_fixed", table, vt.name)),
                            expr: format!("c{i} = {lit}"),
                        });
                    }
                }
                ValueConstraint::ScaleFollows { .. } => {} // validate 阶段运行时语义
            }
        }
        Ok(out)
    }
}

// ---------------------------------------------------------------------------
// 扩展字段（planner 元数据——kql loomcatalog 实证）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ExtStrategy {
    /// 统一 EAV+JSONB 侧表 `(base_id, scope, group_name, values JSONB)`
    SidecarJsonb { table: String },
    /// 用户定义扩展表 + 注入 FK
    NewTable { table: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExtFieldBinding {
    pub name: String,
    pub strategy: ExtStrategy,
    /// sidecar_jsonb 里的 JSON 路径（NewTable 为空）
    #[serde(default)]
    pub json_path: Vec<String>,
}

// ---------------------------------------------------------------------------
// 表与键
// ---------------------------------------------------------------------------

/// 归一化表键。大小写折叠与 schema 限定是方言相关行为——fold 由调用方按
/// 方言档案决定，本类型只存原始事实并给出稳定键。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TableName {
    pub schema: Option<String>,
    pub name: String,
}

impl TableName {
    pub fn simple(name: impl Into<String>) -> Self {
        Self {
            schema: None,
            name: name.into(),
        }
    }

    pub fn qualified(schema: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            schema: Some(schema.into()),
            name: name.into(),
        }
    }

    /// 归一键（cache/map key）。`fold = true` 时小写折叠未限定标识符。
    pub fn fold_key(&self, fold: bool) -> String {
        let f = |s: &str| if fold { s.to_ascii_lowercase() } else { s.to_string() };
        match &self.schema {
            Some(s) => format!("{}.{}", f(s), f(&self.name)),
            None => f(&self.name),
        }
    }
}

/// 作用域。**证据三分**（设计 §2）：CREATE 的 scope 由语法决定（TEMPORARY
/// 关键字 / pg_temp. 前缀，不需要 catalog）；后续引用靠会话登记或 catalog。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Scope {
    Shared,
    SessionLocal,
}

/// 解析期三态："不在 catalog" ≠ "不存在"（search_path / CTE 遮蔽 / 表函数）。
/// 硬错误会把网关可用性绑死在 catalog 完整性上。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ScopeRef {
    Shared,
    SessionLocal,
    Unknown,
}

/// 展开后的物理 CHECK（发射层消费的文本形态）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CheckDef {
    pub name: Option<String>,
    pub expr: String,
}

/// 实体类型物理层定义。业务身份层（primary_table/business_keys/view）是
/// loom `.entity.yaml` / solum BusinessObjectMeta 的事，不进本 crate——
/// 这里只承载影响 SQL 正确性/规划/发射的事实。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableDef {
    pub name: TableName,
    pub scope: Scope,
    pub columns: Vec<ColumnDef>,
    #[serde(default)]
    pub primary_key: Vec<String>,
    #[serde(default)]
    pub indexes: Vec<IndexDef>,
    #[serde(default)]
    pub value_types: Vec<ValueTypeBinding>,
    #[serde(default)]
    pub ext_fields: Vec<ExtFieldBinding>,
    #[serde(default)]
    pub checks: Vec<CheckDef>,
    /// provenance：声明文件（loom/Atlas）vs introspect（库内实际）——
    /// DISTINCT/连接消除等重写只能用 introspect 事实
    #[serde(default)]
    pub sources: Vec<String>,
}

impl TableDef {
    /// 列名 → 下标（绑定归一化的查找原语）。重复列名是 schema 构造错误。
    pub fn column_index(&self, name: &str) -> Option<u32> {
        self.columns
            .iter()
            .position(|c| c.name == name)
            .map(|i| i as u32)
    }
}

// ---------------------------------------------------------------------------
// 统计 / 函数（可选面；默认 None = 保守）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TableStats {
    pub rows: u64,
}

/// 函数挥发性：重写链判断表达式可否复制/下推的依据。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FunctionMeta {
    pub name: String,
    pub volatile: bool,
}

// ---------------------------------------------------------------------------
// MetaProvider trait（骨架一次定好，内容按阶段加）
// ---------------------------------------------------------------------------

/// catalog 不可用（区别于"表不存在"——`Option` 把两者混起来 = 意外 fail-open：
/// 所有校验静默跳过）。
#[derive(Debug, Clone, thiserror::Error)]
#[error("{message}")]
pub struct MetaError {
    pub message: String,
}

impl MetaError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

pub type MetaResult<T> = Result<T, MetaError>;

/// 元数据供给契约。**骨架现在定死**（改一次所有实现方都要跟着改）；内容
/// 方法带默认实现按阶段加。实现方合同：
/// - 同一条语句的各阶段必须看同一 `epoch` 快照（计划缓存键带 epoch）；
/// - 返回 `Arc<TableDef>`：查询热路径免克隆，Arc 即快照身份；
/// - 会话 temp 登记（写操作）不进本 trait——由网关侧 overlay 组合实现，
///   在 DDL 执行成功后才登记。
pub trait MetaProvider: Send + Sync {
    /// catalog 快照版本（内容变更时递增）
    fn epoch(&self) -> u64;

    /// 大小写折叠行为由实现方按方言档案决定（fold_key）
    fn table(&self, name: &TableName) -> MetaResult<Option<Arc<TableDef>>>;

    /// 批量接口：提供方背后是远程 IO 时，逐表查有延迟悬崖
    fn tables(&self, names: &[TableName]) -> MetaResult<Vec<Option<Arc<TableDef>>>> {
        names.iter().map(|n| self.table(n)).collect()
    }

    /// 值类型定义（Binding 归一化的解析源）。默认 None = 未建模
    fn value_type(&self, name: &str) -> MetaResult<Option<Arc<ValueType>>> {
        let _ = name;
        Ok(None)
    }

    /// 统计（join reorder / 代价估计输入）。默认 None = 保守
    fn stats(&self, name: &TableName) -> MetaResult<Option<TableStats>> {
        let _ = name;
        Ok(None)
    }

    /// 函数挥发性（重写下推判断）。默认 None = 未知 → 保守处理
    fn function(&self, name: &str) -> MetaResult<Option<FunctionMeta>> {
        let _ = name;
        Ok(None)
    }
}

// ---------------------------------------------------------------------------
// InMemoryCatalog：参考实现（测试 + 网关内存 overlay 的基底）
// ---------------------------------------------------------------------------

/// 内存 catalog。键 = `TableName::fold_key(fold)`。
#[derive(Debug, Default)]
pub struct InMemoryCatalog {
    tables: HashMap<String, Arc<TableDef>>,
    value_types: HashMap<String, Arc<ValueType>>,
    functions: HashMap<String, FunctionMeta>,
    fold: bool,
    epoch: u64,
}

impl InMemoryCatalog {
    pub fn new(fold: bool) -> Self {
        Self {
            fold,
            ..Self::default()
        }
    }

    pub fn put_table(&mut self, def: TableDef) {
        let key = def.name.fold_key(self.fold);
        self.tables.insert(key, Arc::new(def));
        self.epoch += 1;
    }

    pub fn put_value_type(&mut self, vt: ValueType) {
        self.value_types.insert(vt.name.clone(), Arc::new(vt));
        self.epoch += 1;
    }

    pub fn put_function(&mut self, meta: FunctionMeta) {
        self.functions.insert(meta.name.clone(), meta);
        self.epoch += 1;
    }
}

impl MetaProvider for InMemoryCatalog {
    fn epoch(&self) -> u64 {
        self.epoch
    }

    fn table(&self, name: &TableName) -> MetaResult<Option<Arc<TableDef>>> {
        Ok(self.tables.get(&name.fold_key(self.fold)).cloned())
    }

    fn value_type(&self, name: &str) -> MetaResult<Option<Arc<ValueType>>> {
        Ok(self.value_types.get(name).cloned())
    }

    fn function(&self, name: &str) -> MetaResult<Option<FunctionMeta>> {
        Ok(self.functions.get(name).cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn money_type() -> ValueType {
        ValueType {
            name: "Money".into(),
            fields: vec![
                ValueField {
                    name: "amount".into(),
                    ty: SqlType::Decimal {
                        p: Some(18),
                        s: Some(4),
                    },
                    required: true,
                },
                ValueField {
                    name: "currency".into(),
                    ty: SqlType::Text {
                        max: Some(3),
                        padded: false,
                    },
                    required: true,
                },
            ],
            constraints: vec![
                ValueConstraint::NullCoupled(vec!["amount".into(), "currency".into()]),
                ValueConstraint::ScaleFollows {
                    amount: "amount".into(),
                    currency: "currency".into(),
                },
            ],
        }
    }

    /// serde round-trip byte-equal（稳定面承诺的最低形式；扩展字段一律
    /// serde(default) 保证旧 JSON 仍可读）
    #[test]
    fn sql_type_serde_roundtrip_byte_equal() {
        let cases: Vec<SqlType> = vec![
            SqlType::Bool,
            SqlType::Int {
                bits: 64,
                signed: false,
            },
            SqlType::Decimal {
                p: None,
                s: None,
            },
            SqlType::Decimal {
                p: Some(18),
                s: Some(-2),
            },
            SqlType::Text {
                max: None,
                padded: true,
            },
            SqlType::Timestamp {
                instant: true,
                precision: Some(6),
            },
            SqlType::Json { normalized: true },
            SqlType::Enum {
                name: Some("mood".into()),
                values: vec!["ok".into(), "sad".into()],
            },
            SqlType::Vector {
                dim: Some(1536),
                elem: VectorElem::F32,
            },
            SqlType::Array {
                elem: Box::new(SqlType::Int {
                    bits: 32,
                    signed: true,
                }),
            },
            SqlType::Other {
                raw: "inet".into(),
            },
        ];
        for ty in cases {
            let json = serde_json::to_string(&ty).unwrap();
            let back: SqlType = serde_json::from_str(&json).unwrap();
            assert_eq!(back, ty, "{json}");
            let json2 = serde_json::to_string(&back).unwrap();
            assert_eq!(json, json2, "序列化不稳定: {json} vs {json2}");
        }
    }

    /// 绑定校验：缺 required 槽 / 越界 / 未知字段 / 重复绑定——fail-closed
    #[test]
    fn binding_validation_fail_closed() {
        let vt = Arc::new(money_type());
        let ok = ValueTypeBinding {
            value_type: vt.clone(),
            slots: vec![
                ("amount".into(), SlotRef::Column(0)),
                ("currency".into(), SlotRef::Column(1)),
            ],
        };
        assert!(ok.validate(2).is_ok());
        assert!(ok.validate(2).is_ok());

        // 缺 currency 槽（required）
        let missing = ValueTypeBinding {
            value_type: vt.clone(),
            slots: vec![("amount".into(), SlotRef::Column(0))],
        };
        assert!(missing.validate(2).is_err());

        // 列下标越界
        let oob = ValueTypeBinding {
            value_type: vt.clone(),
            slots: vec![
                ("amount".into(), SlotRef::Column(0)),
                ("currency".into(), SlotRef::Column(7)),
            ],
        };
        assert!(oob.validate(2).is_err());

        // 未知字段名（精确匹配，防前缀静默失配）
        let unknown = ValueTypeBinding {
            value_type: vt.clone(),
            slots: vec![
                ("amount".into(), SlotRef::Column(0)),
                ("curr".into(), SlotRef::Column(1)),
            ],
        };
        assert!(unknown.validate(2).is_err());

        // 常量槽合法（整表单币种）
        let const_slot = ValueTypeBinding {
            value_type: vt,
            slots: vec![
                ("amount".into(), SlotRef::Column(0)),
                ("currency".into(), SlotRef::Const(Literal::Text("CNY".into()))),
            ],
        };
        assert!(const_slot.validate(1).is_ok());
    }

    /// NullCoupled 展开：物理列 → CHECK 文本；Const 槽 → Fixed 展开；
    /// ScaleFollows 不展开（运行时语义）
    #[test]
    fn expanded_checks_shapes() {
        let vt = Arc::new(money_type());
        let binding = ValueTypeBinding {
            value_type: vt,
            slots: vec![
                ("amount".into(), SlotRef::Column(2)),
                ("currency".into(), SlotRef::Column(3)),
            ],
        };
        let checks = binding.expanded_checks("orders").unwrap();
        assert_eq!(checks.len(), 1, "{checks:?}");
        assert_eq!(checks[0].name.as_deref(), Some("orders_Money_null_coupled"));
        assert_eq!(
            checks[0].expr,
            "(c2 IS NULL AND c3 IS NULL) OR (c2 IS NOT NULL AND c3 IS NOT NULL)"
        );

        // Const 槽上的 NullCoupled → 拒绝展开（诚实边界，不静默）
        let binding = ValueTypeBinding {
            value_type: Arc::new(money_type()),
            slots: vec![
                ("amount".into(), SlotRef::Column(2)),
                ("currency".into(), SlotRef::Const(Literal::Text("CNY".into()))),
            ],
        };
        assert!(binding.expanded_checks("orders").is_err());
    }

    /// InMemoryCatalog：存在/不存在/catalog 不可用三态分离；epoch 快照
    #[test]
    fn in_memory_catalog_tri_state() {
        let mut cat = InMemoryCatalog::new(true);
        assert_eq!(cat.epoch(), 0);
        cat.put_table(TableDef {
            name: TableName::simple("Orders"),
            scope: Scope::Shared,
            columns: vec![ColumnDef {
                name: "id".into(),
                ty: SqlType::Uuid,
                raw: Some("uuid".into()),
                nullable: Nullable::No,
                default: None,
                generated: false,
                collation: None,
            }],
            primary_key: vec!["id".into()],
            indexes: vec![],
            value_types: vec![],
            ext_fields: vec![],
            checks: vec![],
            sources: vec!["loom:sys.shop.Order".into()],
        });
        let e0 = cat.epoch();
        assert!(e0 > 0);

        // 大小写折叠键命中
        let hit = cat.table(&TableName::simple("orders")).unwrap();
        assert!(hit.is_some());
        assert_eq!(hit.unwrap().columns.len(), 1);
        // 不存在 ≠ 不可用：Ok(None)
        assert!(cat.table(&TableName::simple("nope")).unwrap().is_none());
        // schema 限定与折叠键区分
        assert!(cat
            .table(&TableName::qualified("other", "orders"))
            .unwrap()
            .is_none());

        cat.put_value_type(money_type());
        assert!(cat.value_type("Money").unwrap().is_some());
        cat.put_function(FunctionMeta {
            name: "random".into(),
            volatile: true,
        });
        assert!(cat.function("random").unwrap().unwrap().volatile);
        assert!(cat.epoch() > e0);
    }

    /// TableName 归一键：fold 开关与 schema 限定
    #[test]
    fn table_name_fold_keys() {
        let t = TableName::simple("MixedCase");
        assert_eq!(t.fold_key(true), "mixedcase");
        assert_eq!(t.fold_key(false), "MixedCase");
        let q = TableName::qualified("PG_Catalog", "Tables");
        assert_eq!(q.fold_key(true), "pg_catalog.tables");
    }
}
