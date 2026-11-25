//! sltAST：SQLite 方言原始形态，镜像上游 sqlite3 节点模型
//! （Expr 链 + Select/SrcList/ExprList/Trigger/Window/Upsert/CTE）。
//!
//! 字段命名对齐 sqliteInt.h 的对应结构（pLeft→left、x.pList→args、
//! u.zToken→tok…），动作翻译（actions.rs）按 parse.y 的 C 动作逐条直译。
//! 本层不做语义恢复（那是 dendro-sql 侧 lowering 的事），只忠实承载
//! 语法动作构造出的形状。

use crate::span::Span;
use std::fmt::Write as _;

/// 带源码区间的字符串（tokenExpr/sqlite3Dequote 产物：text 为去引号文本）。
#[derive(Debug, Clone, PartialEq)]
pub struct SStr {
    pub text: String,
    pub span: Span,
}

impl SStr {
    pub fn new(text: impl Into<String>, span: Span) -> SStr {
        SStr { text: text.into(), span }
    }
}

/// Expr 节点，镜像 sqlite3 Expr（op + pLeft/pRight + x.pList/x.pSelect + u.zToken）。
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub op: EOp,
    pub span: Span,
    pub left: Option<Box<Expr>>,
    pub right: Option<Box<Expr>>,
    /// x.pList：函数参数 / IN 列表 / BETWEEN 界 / CASE 分支 / 向量
    pub args: Option<ExprList>,
    /// x.pSelect：子查询 / EXISTS / IN (SELECT …)
    pub select: Option<Box<Select>>,
    /// u.zToken：标识符/变量名/函数名/COLLATE 名/CAST 类型名/RAISE 消息等
    pub tok: Option<SStr>,
    /// TK_COLUMN 的表限定（a.b 形态：tok=列名, table=表名；a.b.c：table=表名+db? 
    /// sqlite3 用 u3 三段结构，这里以 db/tbl/col 三个字段近似，db 放 tok 前缀）
    pub table: Option<SStr>,
    /// 窗口定义（OVER …）或 FILTER 的挂载
    pub window: Option<Box<WindowDef>>,
    /// FILTER (WHERE …)
    pub filter: Option<Box<Expr>>,
    /// 函数 DISTINCT 关键字（EP_Distinct）
    pub distinct: bool,
    /// op 专属小整数（RAISE 的 OE 码等，镜像 sqlite3 的 affExpr/u 字段袋）
    pub num: Option<i64>,
}

impl Expr {
    pub fn leaf(op: EOp, span: Span) -> Expr {
        Expr {
            op,
            span,
            left: None,
            right: None,
            args: None,
            select: None,
            tok: None,
            table: None,
            window: None,
            filter: None,
            distinct: false,
            num: None,
        }
    }

    pub fn with_tok(mut self, tok: SStr) -> Expr {
        self.tok = Some(tok);
        self
    }

    pub fn unary(op: EOp, span: Span, e: Expr) -> Box<Expr> {
        Box::new(Expr { left: Some(Box::new(e)), ..Expr::leaf(op, span) })
    }

    /// x.pList 直挂（TK_VECTOR 等构造用）。
    pub fn with_args(mut self, l: ExprList) -> Expr {
        self.args = Some(l);
        self
    }

    pub fn binary(op: EOp, span: Span, l: Expr, r: Expr) -> Expr {
        Expr {
            left: Some(Box::new(l)),
            right: Some(Box::new(r)),
            ..Expr::leaf(op, span)
        }
    }
}

/// Expr 语义码，镜像 TK_*（动作直译使用的全集）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EOp {
    // 字面量/标识符
    Id,
    Column,
    Integer,
    Float,
    String,
    Blob,
    QNumber,
    Variable,
    Null,
    TrueFalse, // TRUE/FALSE（sqlite3 TK_TRUEFALSE）
    CtimeKw,
    // 结构
    Function,
    Asterisk, // count(*) 里的 *（sqlite3 TK_ASTERISK）
    Dot,
    Select,
    Exists,
    In,
    Between,
    Case,
    Cast,
    Collate,
    Raise,
    Vector,
    Span,
    Truth, // IS TRUE / IS NOT FALSE …
    // 一元
    Bitnot,
    Not,
    Isnull,
    Notnull,
    Uminus,
    Uplus,
    // 二元（比较/逻辑/算术）
    And,
    Or,
    Is,
    Isnot,
    LikeKw,
    Glob,
    Regexp,
    Match,
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
    Escape,
    Bitand,
    Bitor,
    Lshift,
    Rshift,
    Plus,
    Minus,
    Star,
    Slash,
    Rem,
    Concat,
    Ptr,
}

impl EOp {
    /// LIKE 家族的中缀拼写 → EOp（上游以 TK_FUNCTION + 函数名承载）。
    pub fn from_like_name(name: &str) -> EOp {
        match name {
            "LIKE" => EOp::LikeKw,
            "GLOB" => EOp::Glob,
            "REGEXP" => EOp::Regexp,
            "MATCH" => EOp::Match,
            _ => EOp::Function,
        }
    }

    /// 调试渲染名（TK_ 风格）。
    pub fn name(self) -> &'static str {
        use EOp::*;
        match self {
            Id => "TK_ID",
            Column => "TK_COLUMN",
            Integer => "TK_INTEGER",
            Float => "TK_FLOAT",
            String => "TK_STRING",
            Blob => "TK_BLOB",
            QNumber => "TK_QNUMBER",
            Variable => "TK_VARIABLE",
            Null => "TK_NULL",
            TrueFalse => "TK_TRUEFALSE",
            CtimeKw => "TK_CTIME_KW",
            Function => "TK_FUNCTION",
            Asterisk => "TK_ASTERISK",
            Dot => "TK_DOT",
            Select => "TK_SELECT",
            Exists => "TK_EXISTS",
            In => "TK_IN",
            Between => "TK_BETWEEN",
            Case => "TK_CASE",
            Cast => "TK_CAST",
            Collate => "TK_COLLATE",
            Raise => "TK_RAISE",
            Vector => "TK_VECTOR",
            Span => "TK_SPAN",
            Truth => "TK_TRUTH",
            Bitnot => "TK_BITNOT",
            Not => "TK_NOT",
            Isnull => "TK_ISNULL",
            Notnull => "TK_NOTNULL",
            Uminus => "TK_UMINUS",
            Uplus => "TK_UPLUS",
            And => "TK_AND",
            Or => "TK_OR",
            Is => "TK_IS",
            Isnot => "TK_ISNOT",
            LikeKw => "TK_LIKE_KW",
            Glob => "TK_GLOB",
            Regexp => "TK_REGEXP",
            Match => "TK_MATCH",
            Eq => "TK_EQ",
            Ne => "TK_NE",
            Gt => "TK_GT",
            Ge => "TK_GE",
            Lt => "TK_LT",
            Le => "TK_LE",
            Escape => "TK_ESCAPE",
            Bitand => "TK_BITAND",
            Bitor => "TK_BITOR",
            Lshift => "TK_LSHIFT",
            Rshift => "TK_RSHIFT",
            Plus => "TK_PLUS",
            Minus => "TK_MINUS",
            Star => "TK_STAR",
            Slash => "TK_SLASH",
            Rem => "TK_REM",
            Concat => "TK_CONCAT",
            Ptr => "TK_PTR",
        }
    }

    /// round-trip 反序列化的中缀拼写（Binary 形态用）。
    pub fn infix(self) -> Option<&'static str> {
        use EOp::*;
        Some(match self {
            And => "AND",
            Or => "OR",
            Is => "IS",
            Isnot => "IS NOT",
            LikeKw => "LIKE",
            Glob => "GLOB",
            Regexp => "REGEXP",
            Match => "MATCH",
            Eq => "=",
            Ne => "<>",
            Gt => ">",
            Ge => ">=",
            Lt => "<",
            Le => "<=",
            Bitand => "&",
            Bitor => "|",
            Lshift => "<<",
            Rshift => ">>",
            Plus => "+",
            Minus => "-",
            Star => "*",
            Slash => "/",
            Rem => "%",
            Concat => "||",
            Ptr => "->",
            _ => return None,
        })
    }
}

/// ExprList（sqlite3 ExprList：pExpr + zName + span + 排序标志）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ExprList {
    pub items: Vec<Elem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Elem {
    pub expr: Expr,
    /// AS 别名（zName）
    pub name: Option<SStr>,
    /// 语法原文区间（sqlite3ExprListSetSpan 产物；unparse 用）
    pub text_span: Option<Span>,
    /// ORDER BY 排序方向（sortFlags）
    pub sort_order: Option<SortDir>,
    /// NULLS FIRST/LAST
    pub sort_nulls: Option<NullsSort>,
    /// 函数 ORDER BY 形态（sqlite3 ExprList bSorterRef 位）
    pub sorter_ref: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDir {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NullsSort {
    First,
    Last,
}

impl ExprList {
    pub fn new() -> ExprList {
        ExprList::default()
    }

    /// sqlite3ExprListAppend：追加表达式。
    pub fn append(&mut self, e: Expr) {
        self.items.push(Elem {
            expr: e,
            name: None,
            text_span: None,
            sort_order: None,
            sort_nulls: None,
            sorter_ref: false,
        });
    }

    pub fn push(&mut self, item: Elem) {
        self.items.push(item);
    }

    pub fn take_or_default(&mut self) -> ExprList {
        std::mem::take(self)
    }
}

/// IdList（sqlite3 IdList：名字 + span）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct IdList {
    pub items: Vec<SStr>,
}

impl IdList {
    pub fn append(&mut self, s: SStr) {
        self.items.push(s);
    }
}

/// 连接类型标志，镜像 sqlite3 JT_* 位。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct JoinFlags(pub u32);
impl JoinFlags {
    pub const INNER: u32 = 0x01;
    pub const CROSS: u32 = 0x02;
    pub const NATURAL: u32 = 0x04;
    pub const LEFT: u32 = 0x08;
    pub const RIGHT: u32 = 0x10;
    pub const OUTER: u32 = 0x20;
    pub const LINNER: u32 = 0x40; // JOIN_KEYWORD 形态（joinop ::= JOIN_KW）
}

/// FROM 子句（sqlite3 SrcList）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SrcList {
    pub items: Vec<SrcItem>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SrcItem {
    /// 表名（xffullname/nm dbnm：db 与 table 分段）
    pub db: Option<SStr>,
    pub table: Option<SStr>,
    /// 别名（AS / 隐式）
    pub alias: Option<SStr>,
    /// 子查询（含其内部 ORDER/LIMIT 已挂到 Select 上）
    pub select: Option<Box<Select>>,
    /// join ON 约束（挂在右侧项上，与 sqlite3 一致）
    pub on: Option<Box<Expr>>,
    /// join USING 列表
    pub using: Option<IdList>,
    pub jointype: JoinFlags,
    pub not_indexed: bool,
    pub indexed_by: Option<SStr>,
    /// 表值函数参数（nm(dbnm)(exprlist) 形态，sqlite3 isTabFunc）
    pub func_args: Option<ExprList>,
}

/// 复合选择操作（sqlite3 Select.op）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompoundOp {
    Union,
    UnionAll,
    Except,
    Intersect,
}

/// 排序项（ORDER BY 单项，sqlite3 以 ExprList.sortFlags 承载，这里平铺）。
pub type OrderList = ExprList;

/// 窗口定义（sqlite3 Window：PARTITION/ORDER/RANGE-ROWS/bounds/EXCLUDE）。
#[derive(Debug, Clone, PartialEq)]
pub struct WindowDef {
    pub span: Span,
    /// OVER name 引用命名窗口
    pub name: Option<SStr>,
    /// WINDOW w AS (…) 的名字（定义处）
    pub defined_as: Option<SStr>,
    pub partition: Option<ExprList>,
    pub order_by: Option<ExprList>,
    pub frame: Option<Frame>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub mode: FrameMode,
    pub start: FrameBound,
    pub end: Option<FrameBound>,
    pub exclude: Option<Exclude>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameMode {
    Range,
    Rows,
    Groups,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrameBound {
    /// eType：0=UNBOUNDED? 镜像 sqlite3：TK_UNBOUNDED 等；这里语义化
    pub kind: BoundKind,
    pub expr: Option<Expr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundKind {
    UnboundedPreceding,
    Preceding,
    CurrentRow,
    Following,
    UnboundedFollowing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exclude {
    NoOthers,
    CurrentRow,
    Group,
    Ties,
}

/// CTE（sqlite3 With/CTE）。
#[derive(Debug, Clone, PartialEq)]
pub struct Cte {
    pub name: SStr,
    pub columns: Option<IdList>,
    pub select: Box<Select>,
    pub materialized: Option<bool>, // Some(true)=MATERIALIZED, Some(false)=NOT MATERIALIZED
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct With {
    pub recursive: bool,
    pub ctes: Vec<Cte>,
}

/// SELECT（sqlite3 Select 镜像）。
#[derive(Debug, Clone, PartialEq)]
pub struct Select {
    pub cols: ExprList,
    pub from: Option<SrcList>,
    pub where_: Option<Box<Expr>>,
    pub group_by: Option<ExprList>,
    pub having: Option<Box<Expr>>,
    /// 复合链（sqlite3 pPrior + op/all）
    pub prior: Option<Box<Select>>,
    pub op: Option<CompoundOp>,
    pub all: bool,
    pub order_by: Option<ExprList>,
    pub limit: Option<Box<Expr>>,
    pub offset: Option<Box<Expr>>,
    pub with: Option<Box<With>>,
    /// VALUES 形态的行集（每行一个 ExprList）
    pub values: Option<Vec<ExprList>>,
    /// 命名窗口定义（WINDOW w AS (…)）
    pub window_defs: Vec<WindowDef>,
    /// DISTINCT/ALL
    pub distinct: Option<bool>,
    pub span: Span,
}

impl Select {
    pub fn empty(span: Span) -> Select {
        Select {
            cols: ExprList::new(),
            from: None,
            where_: None,
            group_by: None,
            having: None,
            prior: None,
            op: None,
            all: false,
            order_by: None,
            limit: None,
            offset: None,
            with: None,
            values: None,
            window_defs: Vec::new(),
            distinct: None,
            span,
        }
    }
}

// ---------------------------------------------------------------------------
// DML / DDL
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnConflictAction {
    Rollback,
    Abort,
    Fail,
    Ignore,
    Replace,
}

/// INSERT（镜像 sqlite3Insert 参数组）。
#[derive(Debug, Clone, PartialEq)]
pub struct Insert {
    pub replace_or: Option<OnConflictAction>,
    pub db: Option<SStr>,
    pub table: SStr,
    pub columns: Option<IdList>,
    pub source: Option<Box<Select>>,
    pub default_values: bool,
    pub upsert: Option<Box<Upsert>>,
    pub returning: Option<ExprList>,
    pub span: Span,
}

/// UPSERT（sqlite3 Upsert）。
#[derive(Debug, Clone, PartialEq)]
pub struct Upsert {
    /// ON CONFLICT (…) WHERE …
    pub target: Option<ExprList>,
    pub target_where: Option<Box<Expr>>,
    /// DO UPDATE：SET 列表 + WHERE；DO NOTHING 时为 None
    pub update: Option<(ExprList, Option<Box<Expr>>)>,
    /// 链式下一级（sqlite3 Upsert.pNext）
    pub next: Option<Box<Upsert>>,
}

/// UPDATE。
#[derive(Debug, Clone, PartialEq)]
pub struct Update {
    pub replace_or: Option<OnConflictAction>,
    pub db: Option<SStr>,
    pub table: SStr,
    pub indexed_by: Option<SStr>,
    pub not_indexed: bool,
    pub sets: ExprList,
    pub from: Option<SrcList>,
    pub where_: Option<Box<Expr>>,
    pub returning: Option<ExprList>,
    pub span: Span,
}

/// DELETE。
#[derive(Debug, Clone, PartialEq)]
pub struct Delete {
    pub replace_or: Option<OnConflictAction>,
    pub db: Option<SStr>,
    pub table: SStr,
    pub indexed_by: Option<SStr>,
    pub not_indexed: bool,
    pub where_: Option<Box<Expr>>,
    pub returning: Option<ExprList>,
    pub span: Span,
}

// --- CREATE TABLE ---

#[derive(Debug, Clone, PartialEq)]
pub struct CreateTable {
    pub temp: bool,
    pub if_not_exists: bool,
    pub db: Option<SStr>,
    pub name: SStr,
    /// 列定义与表约束，按声明顺序
    pub body: Vec<TableElem>,
    pub without_rowid: bool,
    pub strict: bool, // table_option STRICT
    /// CREATE TABLE … AS SELECT
    pub select: Option<Box<Select>>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TableElem {
    Column(ColumnDef),
    Constraint(TableConstraint),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnDef {
    pub name: SStr,
    /// 类型名 token 序列（typetoken 原文，含 (n,m) 区间）
    pub type_: Option<TypeName>,
    pub constraints: Vec<ColumnConstraint>,
    pub span: Span,
}

/// 类型名（sqlite3 以 token 串承载，这里保原文 + 结构化（(n,m)））。
#[derive(Debug, Clone, PartialEq)]
pub struct TypeName {
    pub text: String,
    pub n: Option<Expr>,
    pub m: Option<Expr>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnConstraint {
    pub name: Option<SStr>,
    pub kind: ColumnConstraintKind,
    pub on_conflict: Option<OnConflictAction>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ColumnConstraintKind {
    NotNull,
    Primary { autoincrement: bool, sort: Option<SortDir> },
    Unique { sort: Option<SortDir> },
    Check(Expr),
    Default(Expr),
    Collate(SStr),
    References(FkClause),
    /// GENERATED ALWAYS AS / AS (…) STORED|VIRTUAL
    Generated { expr: Expr, stored: bool },
}

#[derive(Debug, Clone, PartialEq)]
pub struct FkClause {
    /// REFERENCES 目标表
    pub target: SStr,
    pub columns: Option<IdList>,
    pub actions: Vec<FkAction>,
    pub defer: Option<FkDefer>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FkAction {
    OnDelete(FkAct),
    OnInsert(FkAct),
    OnUpdate(FkAct),
    Match(SStr),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FkAct {
    SetNull,
    SetDefault,
    Cascade,
    Restrict,
    NoAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FkDefer {
    NotDeferred,
    InitiallyDeferred,
    InitiallyImmediate,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TableConstraint {
    Primary {
        name: Option<SStr>,
        columns: ExprList,
        on_conflict: Option<OnConflictAction>,
        span: Span,
    },
    Unique {
        name: Option<SStr>,
        columns: ExprList,
        on_conflict: Option<OnConflictAction>,
        span: Span,
    },
    Check {
        name: Option<SStr>,
        expr: Expr,
        on_conflict: Option<OnConflictAction>,
        span: Span,
    },
    ForeignKey {
        name: Option<SStr>,
        columns: IdList,
        fk: FkClause,
        span: Span,
    },
}

/// DROP 系列。
#[derive(Debug, Clone, PartialEq)]
pub enum DropKind {
    Table,
    View,
    Index,
    Trigger,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Drop {
    pub kind: DropKind,
    pub if_exists: bool,
    pub db: Option<SStr>,
    pub name: SStr,
    pub span: Span,
}

/// CREATE INDEX。
#[derive(Debug, Clone, PartialEq)]
pub struct CreateIndex {
    pub unique: bool,
    pub if_not_exists: bool,
    pub db: Option<SStr>,
    pub name: SStr,
    pub table: SStr,
    pub columns: ExprList, // indexed column list（含 collate/asc/desc）
    pub where_: Option<Box<Expr>>,
    pub span: Span,
}

/// CREATE VIEW。
#[derive(Debug, Clone, PartialEq)]
pub struct CreateView {
    pub temp: bool,
    pub if_not_exists: bool,
    pub db: Option<SStr>,
    pub name: SStr,
    pub columns: Option<IdList>,
    pub select: Box<Select>,
    pub span: Span,
}

/// CREATE TRIGGER。
#[derive(Debug, Clone, PartialEq)]
pub struct CreateTrigger {
    pub temp: bool,
    pub if_not_exists: bool,
    pub db: Option<SStr>,
    pub name: SStr,
    pub before: bool,   // BEFORE / AFTER / INSTEAD OF
    pub instead: bool,
    pub delete: bool,
    pub insert: bool,
    pub update_of: Option<IdList>,
    pub db_name_of_target: Option<SStr>,
    pub table: SStr,
    pub for_each_row: bool,
    pub when: Option<Box<Expr>>,
    pub body: Vec<TriggerStep>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TriggerStep {
    Update { or: Option<OnConflictAction>, db: Option<SStr>, table: SStr, sets: ExprList, from: Option<SrcList>, where_: Option<Box<Expr>> },
    Insert { or: Option<OnConflictAction>, db: Option<SStr>, table: SStr, columns: Option<IdList>, select: Box<Select>, upsert: Option<Box<Upsert>> },
    Delete { db: Option<SStr>, table: SStr, where_: Option<Box<Expr>> },
    Select(Box<Select>),
}

/// PRAGMA。
#[derive(Debug, Clone, PartialEq)]
pub struct Pragma {
    pub db: Option<SStr>,
    pub name: SStr,
    pub value: Option<PragmaValue>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PragmaValue {
    Eq(Expr),
    Args(Option<ExprList>),
}

/// 事务。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxKind {
    Deferred,
    Immediate,
    Exclusive,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SltCmd {
    Select(Box<Select>),
    Insert(Box<Insert>),
    Update(Box<Update>),
    Delete(Box<Delete>),
    CreateTable(Box<CreateTable>),
    CreateIndex(Box<CreateIndex>),
    CreateView(Box<CreateView>),
    CreateTrigger(Box<CreateTrigger>),
    Drop(Box<Drop>),
    Pragma(Box<Pragma>),
    Begin { kind: Option<TxKind>, name: Option<SStr> },
    Commit { name: Option<SStr> },
    Rollback { name: Option<SStr>, to_savepoint: bool, to_name: Option<SStr> },
    Savepoint(SStr),
    Release { name: SStr },
    Attach { expr: Expr, db: SStr, key: Option<Expr> },
    Detach { expr: Expr },
    Analyze { db: Option<SStr>, name: Option<SStr> },
    Vacuum { db: Option<SStr>, into: Option<Expr> },
    Reindex { db: Option<SStr>, name: Option<SStr> },
    Explain { query_plan: bool, cmd: Box<SltCmd> },
    AlterRenameTable { db: Option<SStr>, name: SStr, new_name: SStr },
    AlterAddColumn { db: Option<SStr>, name: SStr, col: Box<ColumnDef> },
    AlterDropColumn { db: Option<SStr>, name: SStr, col: SStr },
    AlterRenameColumn { db: Option<SStr>, name: SStr, old: SStr, new: SStr },
    /// 空语句（单独的 SEMI）
    Nop,
}

/// 批（一个输入串的多语句）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Batch {
    pub stmts: Vec<SltCmd>,
}

// ---------------------------------------------------------------------------
// 调试渲染（golden 比对）与紧凑渲染（round-trip 同构判定，抹去 span）
// ---------------------------------------------------------------------------

impl Expr {
    /// 紧凑渲染（不含 span；round-trip 比对用）。
    pub fn render(&self, out: &mut String) {
        let _ = write!(out, "({}", self.op.name());
        if let Some(t) = &self.tok {
            let _ = write!(out, " {:?}", t.text);
        }
        if let Some(t) = &self.table {
            let _ = write!(out, " tbl {:?}", t.text);
        }
        if let Some(l) = &self.left {
            let _ = write!(out, " ");
            l.render(out);
        }
        if let Some(r) = &self.right {
            let _ = write!(out, " ");
            r.render(out);
        }
        if let Some(a) = &self.args {
            let _ = write!(out, " ");
            a.render(out);
        }
        if let Some(s) = &self.select {
            let _ = write!(out, " ");
            s.render(out);
        }
        if let Some(w) = &self.window {
            let _ = write!(out, " ");
            w.render(out);
        }
        if let Some(f) = &self.filter {
            let _ = write!(out, " (filter ");
            f.render(out);
            out.push(')');
        }
        out.push(')');
    }
}

impl ExprList {
    pub fn render(&self, out: &mut String) {
        let _ = write!(out, "(list");
        for it in &self.items {
            out.push(' ');
            it.expr.render(out);
            if let Some(n) = &it.name {
                let _ = write!(out, " as {:?}", n.text);
            }
            if let Some(d) = it.sort_order {
                let _ = write!(out, " {}", match d { SortDir::Asc => "ASC", SortDir::Desc => "DESC" });
            }
            if let Some(n) = it.sort_nulls {
                let _ = write!(out, " NULLS {}", match n { NullsSort::First => "FIRST", NullsSort::Last => "LAST" });
            }
        }
        out.push(')');
    }
}

impl IdList {
    pub fn render(&self, out: &mut String) {
        let _ = write!(out, "(ids");
        for i in &self.items {
            let _ = write!(out, " {:?}", i.text);
        }
        out.push(')');
    }
}

impl SrcList {
    pub fn render(&self, out: &mut String) {
        let _ = write!(out, "(src");
        for it in &self.items {
            let _ = write!(out, " (item");
            if let Some(d) = &it.db {
                let _ = write!(out, " db {:?}", d.text);
            }
            if let Some(t) = &it.table {
                let _ = write!(out, " table {:?}", t.text);
            }
            if let Some(a) = &it.alias {
                let _ = write!(out, " alias {:?}", a.text);
            }
            if let Some(s) = &it.select {
                let _ = write!(out, " ");
                s.render(out);
            }
            if it.jointype.0 != 0 {
                let _ = write!(out, " jointype {:x}", it.jointype.0);
            }
            if it.not_indexed {
                out.push_str(" NOT-INDEXED");
            }
            if let Some(ib) = &it.indexed_by {
                let _ = write!(out, " INDEXED-BY {:?}", ib.text);
            }
            if let Some(o) = &it.on {
                let _ = write!(out, " (on ");
                o.render(out);
                out.push(')');
            }
            if let Some(u) = &it.using {
                let _ = write!(out, " ");
                u.render(out);
            }
            out.push(')');
        }
        out.push(')');
    }
}

impl WindowDef {
    pub fn render(&self, out: &mut String) {
        let _ = write!(out, "(window");
        if let Some(n) = &self.name {
            let _ = write!(out, " ref {:?}", n.text);
        }
        if let Some(n) = &self.defined_as {
            let _ = write!(out, " name {:?}", n.text);
        }
        if let Some(p) = &self.partition {
            let _ = write!(out, " (partition ");
            p.render(out);
            out.push(')');
        }
        if let Some(o) = &self.order_by {
            let _ = write!(out, " (order ");
            o.render(out);
            out.push(')');
        }
        if let Some(f) = &self.frame {
            let _ = write!(out, " (frame {} ", match f.mode { FrameMode::Range => "RANGE", FrameMode::Rows => "ROWS", FrameMode::Groups => "GROUPS" });
            match f.start.kind {
                BoundKind::UnboundedPreceding => out.push_str("UNBOUNDED-PRECEDING"),
                BoundKind::Preceding => {
                    out.push_str("(PRECEDING ");
                    if let Some(e) = &f.start.expr { e.render(out); }
                    out.push(')');
                }
                BoundKind::CurrentRow => out.push_str("CURRENT-ROW"),
                BoundKind::Following => {
                    out.push_str("(FOLLOWING ");
                    if let Some(e) = &f.start.expr { e.render(out); }
                    out.push(')');
                }
                BoundKind::UnboundedFollowing => out.push_str("UNBOUNDED-FOLLOWING"),
            }
            if let Some(b) = &f.end {
                let _ = write!(out, " AND ");
                match b.kind {
                    BoundKind::UnboundedPreceding => out.push_str("UNBOUNDED-PRECEDING"),
                    BoundKind::Preceding => {
                        out.push_str("(PRECEDING ");
                        if let Some(e) = &b.expr { e.render(out); }
                        out.push(')');
                    }
                    BoundKind::CurrentRow => out.push_str("CURRENT-ROW"),
                    BoundKind::Following => {
                        out.push_str("(FOLLOWING ");
                        if let Some(e) = &b.expr { e.render(out); }
                        out.push(')');
                    }
                    BoundKind::UnboundedFollowing => out.push_str("UNBOUNDED-FOLLOWING"),
                }
            }
            if let Some(x) = f.exclude {
                let _ = write!(out, " EXCLUDE {}", match x { Exclude::NoOthers => "NO-OTHERS", Exclude::CurrentRow => "CURRENT-ROW", Exclude::Group => "GROUP", Exclude::Ties => "TIES" });
            }
            out.push(')');
            // frame end expr
            if let Some(b) = &f.end {
                if let Some(e) = &b.expr {
                    let _ = write!(out, " (end-expr ");
                    e.render(out);
                    out.push(')');
                }
            }
            out.push(')');
        }
        out.push(')');
    }
}

impl Select {
    pub fn render(&self, out: &mut String) {
        let _ = write!(out, "(select");
        if let Some(w) = &self.with {
            let _ = write!(out, " (with{}", if w.recursive { " RECURSIVE" } else { "" });
            for c in &w.ctes {
                let _ = write!(out, " (cte {:?}", c.name.text);
                if let Some(cols) = &c.columns {
                    let _ = write!(out, " ");
                    cols.render(out);
                }
                if let Some(m) = c.materialized {
                    let _ = write!(out, " {}", if m { "MATERIALIZED" } else { "NOT-MATERIALIZED" });
                }
                out.push(' ');
                c.select.render(out);
                out.push(')');
            }
            out.push(')');
        }
        if let Some(d) = self.distinct {
            let _ = write!(out, " {}", if d { "DISTINCT" } else { "ALL" });
        }
        let _ = write!(out, " ");
        self.cols.render(out);
        if let Some(f) = &self.from {
            let _ = write!(out, " (from ");
            f.render(out);
            out.push(')');
        }
        if let Some(w) = &self.where_ {
            let _ = write!(out, " (where ");
            w.render(out);
            out.push(')');
        }
        if let Some(g) = &self.group_by {
            let _ = write!(out, " (group ");
            g.render(out);
            out.push(')');
        }
        if let Some(h) = &self.having {
            let _ = write!(out, " (having ");
            h.render(out);
            out.push(')');
        }
        if let Some(v) = &self.values {
            let _ = write!(out, " (values");
            for row in v {
                let _ = write!(out, " ");
                row.render(out);
            }
            out.push(')');
        }
        if self.window_defs.is_empty() {
        } else {
            let _ = write!(out, " (windows");
            for w in &self.window_defs {
                let _ = write!(out, " ");
                w.render(out);
            }
            out.push(')');
        }
        if let Some(op) = self.op {
            let _ = write!(
                out,
                " (compound {} {} ",
                match op {
                    CompoundOp::Union => "UNION",
                    CompoundOp::UnionAll => "UNION-ALL",
                    CompoundOp::Except => "EXCEPT",
                    CompoundOp::Intersect => "INTERSECT",
                },
                if self.all { "ALL" } else { "" }
            );
            if let Some(p) = &self.prior {
                p.render(out);
            } else {
                out.push('-');
            }
            out.push(')');
        }
        if let Some(o) = &self.order_by {
            let _ = write!(out, " (order ");
            o.render(out);
            out.push(')');
        }
        if let Some(l) = &self.limit {
            let _ = write!(out, " (limit ");
            l.render(out);
            out.push(')');
        }
        if let Some(o) = &self.offset {
            let _ = write!(out, " (offset ");
            o.render(out);
            out.push(')');
        }
        out.push(')');
    }
}

impl Batch {
    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = write!(out, "(batch");
        for s in &self.stmts {
            out.push('\n');
            s.render(&mut out);
        }
        out.push(')');
        out
    }

    pub fn render_compact(&self) -> String {
        let mut out = String::new();
        let _ = write!(out, "(batch");
        for s in &self.stmts {
            out.push(' ');
            s.render(&mut out);
        }
        out.push(')');
        out
    }
}

impl SltCmd {
    pub fn render(&self, out: &mut String) {
        let _ = write!(out, "(cmd");
        match self {
            SltCmd::Nop => {
                let _ = write!(out, " nop");
            }
            SltCmd::Select(s) => {
                out.push(' ');
                s.render(out);
            }
            SltCmd::Explain { query_plan, cmd } => {
                let _ = write!(out, " (explain{} ", if *query_plan { " QUERY-PLAN" } else { "" });
                cmd.render(out);
                out.push(')');
            }
            SltCmd::Begin { kind, name } => {
                let _ = write!(out, " (begin {:?} {:?})", kind, name.as_ref().map(|n| n.text.clone()));
            }
            SltCmd::Commit { name } => {
                let _ = write!(out, " (commit {:?})", name.as_ref().map(|n| n.text.clone()));
            }
            SltCmd::Rollback { name, to_savepoint, to_name } => {
                let _ = write!(
                    out,
                    " (rollback {:?} {} {:?})",
                    name.as_ref().map(|n| n.text.clone()),
                    to_savepoint,
                    to_name.as_ref().map(|n| n.text.clone())
                );
            }
            SltCmd::Savepoint(n) => {
                let _ = write!(out, " (savepoint {:?})", n.text);
            }
            SltCmd::Release { name } => {
                let _ = write!(out, " (release {:?})", name.text);
            }
            SltCmd::Insert(i) => {
                let _ = write!(
                    out,
                    " (insert table {:?} cols {:?} default-values {:?} or {:?}",
                    i.table,
                    i.columns.as_ref().map(|c| { let mut s = String::new(); c.render(&mut s); s }),
                    i.default_values,
                    i.replace_or
                );
                if let Some(s) = &i.source {
                    let _ = write!(out, " ");
                    s.render(out);
                }
                if let Some(u) = &i.upsert {
                    let _ = write!(out, " (upsert");
                    if let Some(t) = &u.target {
                        let _ = write!(out, " ");
                        t.render(out);
                    }
                    if let Some(w) = &u.target_where {
                        let _ = write!(out, " (tw ");
                        w.render(out);
                        out.push(')');
                    }
                    if let Some((sets, w)) = &u.update {
                        let _ = write!(out, " (do-update ");
                        sets.render(out);
                        if let Some(w) = w {
                            let _ = write!(out, " (where ");
                            w.render(out);
                            out.push(')');
                        }
                        out.push(')');
                    }
                    if let Some(n) = &u.next {
                        let _ = write!(out, " (next ");
                        let u2 = Upsert { target: n.target.clone(), target_where: n.target_where.clone(), update: n.update.clone(), next: None };
                        let _ = write!(out, "{:?}", u2);
                        out.push(')');
                    }
                    out.push(')');
                }
                if let Some(r) = &i.returning {
                    let _ = write!(out, " (returning ");
                    r.render(out);
                    out.push(')');
                }
                out.push(')');
            }
            SltCmd::Update(u) => {
                let _ = write!(out, " (update table {:?} or {:?}", u.table, u.replace_or);
                if u.not_indexed {
                    out.push_str(" NOT-INDEXED");
                }
                if let Some(ib) = &u.indexed_by {
                    let _ = write!(out, " INDEXED-BY {:?}", ib.text);
                }
                let _ = write!(out, " ");
                u.sets.render(out);
                if let Some(f) = &u.from {
                    let _ = write!(out, " (from ");
                    f.render(out);
                    out.push(')');
                }
                if let Some(w) = &u.where_ {
                    let _ = write!(out, " (where ");
                    w.render(out);
                    out.push(')');
                }
                if let Some(r) = &u.returning {
                    let _ = write!(out, " (returning ");
                    r.render(out);
                    out.push(')');
                }
                out.push(')');
            }
            SltCmd::Delete(d) => {
                let _ = write!(out, " (delete table {:?} or {:?}", d.table, d.replace_or);
                if d.not_indexed {
                    out.push_str(" NOT-INDEXED");
                }
                if let Some(ib) = &d.indexed_by {
                    let _ = write!(out, " INDEXED-BY {:?}", ib.text);
                }
                if let Some(w) = &d.where_ {
                    let _ = write!(out, " (where ");
                    w.render(out);
                    out.push(')');
                }
                if let Some(r) = &d.returning {
                    let _ = write!(out, " (returning ");
                    r.render(out);
                    out.push(')');
                }
                out.push(')');
            }
            SltCmd::Pragma(p) => {
                let _ = write!(out, " (pragma {:?}.{:?} ", p.db.as_ref().map(|d| d.text.clone()), p.name.text);
                match &p.value {
                    Some(PragmaValue::Eq(e)) => {
                        let _ = write!(out, "= ");
                        e.render(out);
                    }
                    Some(PragmaValue::Args(a)) => {
                        if let Some(a) = a {
                            let _ = write!(out, "(args ");
                            a.render(out);
                            out.push(')');
                        } else {
                            out.push_str("(args)");
                        }
                    }
                    None => {}
                }
                out.push(')');
            }
            SltCmd::CreateTable(t) => {
                let _ = write!(out, " (create-table {}{} {:?}.{:?}", if t.temp { "TEMP " } else { "" }, if t.if_not_exists { "IF-NOT-EXISTS " } else { "" }, t.db.as_ref().map(|d| d.text.clone()), t.name.text);
                for e in &t.body {
                    match e {
                        TableElem::Column(c) => {
                            let _ = write!(out, " (col {:?} type {:?}", c.name.text, c.type_.as_ref().map(|t| t.text.clone()));
                            for cst in &c.constraints {
                                let _ = write!(out, " (cst {:?}", cst.kind);
                                let _ = write!(out, ")");
                            }
                            out.push(')');
                        }
                        TableElem::Constraint(c) => {
                            let _ = write!(out, " (tcst {:?})", c);
                        }
                    }
                }
                if t.without_rowid {
                    out.push_str(" WITHOUT-ROWID");
                }
                if t.strict {
                    out.push_str(" STRICT");
                }
                out.push(')');
            }
            SltCmd::CreateIndex(i) => {
                let _ = write!(out, " (create-index {}{} {:?} ON {:?}", if i.unique { "UNIQUE " } else { "" }, if i.if_not_exists { "IF-NOT-EXISTS " } else { "" }, i.name.text, i.table.text);
                let _ = write!(out, " ");
                i.columns.render(out);
                if let Some(w) = &i.where_ {
                    let _ = write!(out, " (where ");
                    w.render(out);
                    out.push(')');
                }
                out.push(')');
            }
            SltCmd::CreateView(v) => {
                let _ = write!(out, " (create-view {}{} {:?} cols {}", if v.temp { "TEMP " } else { "" }, if v.if_not_exists { "IF-NOT-EXISTS " } else { "" }, v.name.text, v.columns.as_ref().map(|c| { let mut s = String::new(); c.render(&mut s); s }).unwrap_or_default());
                out.push(' ');
                v.select.render(out);
                out.push(')');
            }
            SltCmd::CreateTrigger(t) => {
                let _ = write!(out, " (create-trigger {}{} {:?} {} {:?} body{}{}", if t.temp { "TEMP " } else { "" }, if t.if_not_exists { "IF-NOT-EXISTS " } else { "" }, t.name.text, if t.instead { "INSTEAD-OF" } else if t.before { "BEFORE" } else { "AFTER" }, t.table.text, t.for_each_row, t.body.len());
                out.push(')');
            }
            SltCmd::Drop(d) => {
                let _ = write!(out, " (drop {:?} {} {:?}.{:?})", d.kind, if d.if_exists { "IF-EXISTS" } else { "" }, d.db.as_ref().map(|x| x.text.clone()), d.name.text);
            }
            SltCmd::Attach { expr, db, key } => {
                let _ = write!(out, " (attach ");
                expr.render(out);
                let _ = write!(out, " as {:?}", db.text);
                if let Some(k) = key {
                    let _ = write!(out, " (key ");
                    k.render(out);
                    out.push(')');
                }
                out.push(')');
            }
            SltCmd::Detach { expr } => {
                let _ = write!(out, " (detach ");
                expr.render(out);
                out.push(')');
            }
            SltCmd::AlterRenameTable { db, name, new_name } => {
                let _ = write!(out, " (alter-rename {:?}.{:?} TO {:?})", db.as_ref().map(|x| x.text.clone()), name.text, new_name.text);
            }
            SltCmd::AlterAddColumn { db, name, col } => {
                let _ = write!(out, " (alter-add {:?}.{:?} {:?})", db.as_ref().map(|x| x.text.clone()), name.text, col.name.text);
            }
            SltCmd::AlterDropColumn { db, name, col } => {
                let _ = write!(out, " (alter-drop {:?}.{:?} {:?})", db.as_ref().map(|x| x.text.clone()), name.text, col.text);
            }
            SltCmd::AlterRenameColumn { db, name, old, new } => {
                let _ = write!(out, " (alter-rename-col {:?}.{:?} {:?} TO {:?})", db.as_ref().map(|x| x.text.clone()), name.text, old.text, new.text);
            }
            SltCmd::Analyze { db, name } => {
                let _ = write!(out, " (analyze {:?} {:?})", db.as_ref().map(|x| x.text.clone()), name.as_ref().map(|x| x.text.clone()));
            }
            SltCmd::Vacuum { db, into } => {
                let _ = write!(out, " (vacuum {:?} ", db.as_ref().map(|x| x.text.clone()));
                if let Some(e) = into {
                    let _ = write!(out, "(into ");
                    e.render(out);
                    out.push(')');
                }
                out.push(')');
            }
            SltCmd::Reindex { db, name } => {
                let _ = write!(out, " (reindex {:?} {:?})", db.as_ref().map(|x| x.text.clone()), name.as_ref().map(|x| x.text.clone()));
            }
        }
        out.push(')');
    }
}


/// CREATE TRIGGER 头部（sqlite3BeginTrigger 的参数组，动作线程用）。
#[derive(Debug, Clone, PartialEq)]
pub struct TriggerHead {
    pub temp: bool,
    pub if_not_exists: bool,
    pub name: SStr,
    pub db: Option<SStr>,
    pub before: bool,
    pub instead: bool,
    pub delete: bool,
    pub insert: bool,
    pub update_of: Option<IdList>,
    pub table: SStr,
    pub db_target: Option<SStr>,
    pub for_each_row: bool,
    pub when: Option<Box<Expr>>,
}
