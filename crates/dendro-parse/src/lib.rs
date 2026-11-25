//! dendro-parse：grammar 自有化的三家方言解析器（DESIGN-catalog-statement-ir.md §8）。
//!
//! 架构（MLIR 式分层，nanopass 建设纪律）：
//!
//! ```text
//! .y/.yy 规范语法（剥 C 动作）──→ 产生式表 ──→ [LALR 生成] ──→ 通用语法树
//!                                                                    │
//!    方言词法器（移植 tokenize.c / scan.l / sql_lex.cc）──────────────┤
//!                                                                    ▼
//!                                          dialect.{slt,pg,my}AST（方言原始形态）
//! ```
//!
//! - 本 crate **不依赖** dendro-sql / dendro-core（依赖箭头与 sqlparser 同向）；
//! - 输出：通用语法树 + 方言 AST；lowering 到 dendro-sql 核心 IR 在 dendro-sql 侧；
//! - 语义动作不移植——语义由 lowering pass 从语法形状恢复（pg_query 的
//!   raw parse tree 思想，树模型自有）；
//! - 正确性验证：上游测试语料 + oracle 差分（SQLite amalgamation /
//!   libpg_query，均 dev-only）。
//!
//! 状态：骨架。实现按 P0（SQLite 全链路试点）→ P1（PG）→ P2（MySQL）串行。
