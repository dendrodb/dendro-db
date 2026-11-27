//! 语义动作：parse.y 的 C 动作逐条直译（按 lemon 规则号分派）。
//!
//! - 每条注释保留上游 C 动作原文（完整对照见 rules_gen.rs 的 RULE_C_ACTION）；
//! - sqlite3 的 pParse 线程状态（constraintName/pReturning 等）以 `Aux` 对应字段镜像；
//! - 未翻译的产生式落默认臂：`ParseError::Unsupported`（带产生式名）——铁律：
//!   不 crash、不静默错译，缺口清单按此统计；
//! - 上游把一些形状决定留给后续语义阶段（如 TK_ID/TK_INDEXED/TK_JOIN_KW 统一在
//!   resolve 折叠为 TK_COLUMN）；sltAST 在此处做显式、已记录的形状选择，
//!   见 docs/DEVIATIONS.md。

use super::ast::*;
use super::engine::{sstr_of, Aux, Token, Val};
use super::rules_gen as r;
use super::tables_gen as t;
use crate::error::ParseError;
use crate::span::Span;

/// 规则分派入口。
#[allow(clippy::too_many_lines)]
pub fn apply(rule: i32, rhs: &mut [Val], aux: &mut Aux) -> Result<Val, ParseError> {
    match rule {
        r::R_input_1 => Ok(rhs[0].take()),
        r::R_cmdlist_1 => {
            // cmdlist ::= cmdlist ecmd  {追加}
            // 注意：lemon 对无动作单元规则做 direct-goto 消除（cmdlist ::= ecmd
            // 永不归约，首语句的 cmdlist 值 = ecmd 值），故 $1 可能是单条 Cmd。
            let mut l = match rhs[0].take() {
                Val::Batch(b) => b,
                Val::None => Batch::default(),
                Val::Cmd(c) => {
                    let mut b = Batch::default();
                    b.stmts.push(*c);
                    b
                }
                other => panic!("cmdlist 取值错误 {other:?}"),
            };
            l.stmts.push(take_cmd_opt(rhs[1].take(), aux)?);
            Ok(Val::Batch(l))
        }
        r::R_cmdlist_2 => {
            let mut l = Batch::default();
            l.stmts.push(take_cmd_opt(rhs[0].take(), aux)?);
            Ok(Val::Batch(l))
        }
        r::R_ecmd_1 => Ok(Val::Cmd(Box::new(SltCmd::Nop))),
        r::R_ecmd_2 => {
            // ecmd ::= cmdx SEMI
            let cmd = take_cmd(rhs[0].take(), aux)?;
            Ok(Val::Cmd(Box::new(cmd)))
        }
        r::R_ecmd_3 => {
            // ecmd ::= explain cmdx SEMI {explain = 1|2}
            let flag = rhs[0].as_int();
            let cmd = take_cmd(rhs[1].take(), aux)?;
            Ok(Val::Cmd(Box::new(SltCmd::Explain {
                query_plan: flag == 2,
                cmd: Box::new(cmd),
            })))
        }
        r::R_explain_1 => Ok(Val::Int(1)),
        r::R_explain_2 => Ok(Val::Int(2)),
        r::R_cmdx_1 => Ok(rhs[0].take()), // {sqlite3FinishCoding(pParse);}

        // ---- 事务 ----
        r::R_cmd_1 => {
            // cmd ::= BEGIN transtype trans_opt {sqlite3BeginTransaction(pParse, Y);}
            let kind = int_to_txkind(rhs[1].as_int());
            let name = opt_sstr(&rhs[2], aux);
            Ok(cmd(SltCmd::Begin { kind, name }))
        }
        r::R_transtype_1 => Ok(Val::Int(0)), // {A = TK_DEFERRED;}
        r::R_transtype_2 => Ok(Val::Int(1)), // DEFERRED
        r::R_transtype_3 => Ok(Val::Int(2)), // IMMEDIATE
        r::R_transtype_4 => Ok(Val::Int(3)), // EXCLUSIVE
        r::R_trans_opt_1 => Ok(Val::None),
        r::R_trans_opt_2 => Ok(Val::None),
        r::R_trans_opt_3 => Ok(Val::SStr(rhs[1].take_sstr(aux))),
        r::R_cmd_2 | r::R_cmd_3 => {
            // cmd ::= COMMIT|END trans_opt / ROLLBACK trans_opt
            let name = opt_sstr(&rhs[1], aux);
            Ok(cmd(SltCmd::Commit { name }))
        }
        r::R_cmd_6 => {
            // cmd ::= ROLLBACK trans_opt TO savepoint_opt nm
            let name = rhs[4].take_sstr(aux);
            let to = !rhs[3].is_none();
            Ok(cmd(SltCmd::Rollback { name: opt_sstr(&rhs[1], aux), to_savepoint: to, to_name: Some(name) }))
        }
        r::R_cmd_4 => {
            // cmd ::= SAVEPOINT nm
            Ok(cmd(SltCmd::Savepoint(rhs[1].take_sstr(aux))))
        }
        r::R_cmd_5 => {
            // cmd ::= RELEASE savepoint_opt nm
            Ok(cmd(SltCmd::Release { name: rhs[2].take_sstr(aux) }))
        }
        r::R_savepoint_opt_1 => Ok(Val::None),
        r::R_savepoint_opt_2 => Ok(Val::None),

        // ---- CREATE TABLE ----
        r::R_cmd_38 => {
            // cmd ::= create_table create_table_args
            let mut c = take_create_table(rhs[0].take(), aux)?;
            apply_create_table_args(&mut c, rhs[1].take(), aux)?;
            Ok(cmd(SltCmd::CreateTable(Box::new(c))))
        }
        r::R_create_table_1 => {
            // create_table ::= createkw temp TABLE ifnotexists nm dbnm
            let temp = rhs[1].as_int() != 0;
            let ifne = rhs[3].as_int() != 0;
            let name = rhs[4].take_sstr(aux);
            let db = opt_sstr(&rhs[5], aux);
            Ok(Val::Cmd(Box::new(SltCmd::CreateTable(Box::new(CreateTable {
                temp,
                if_not_exists: ifne,
                db,
                name,
                body: Vec::new(),
                without_rowid: false,
                strict: false,
                span: Span::START,
                select: None,
            })))))
        }
        r::R_createkw_1 => Ok(Val::None), // {disableLookaside(pParse);}
        r::R_ifnotexists_1 => Ok(Val::Int(0)),
        r::R_ifnotexists_2 => Ok(Val::Int(1)),
        r::R_temp_1 => Ok(Val::Int(1)), // {A = pParse->db->init.busy==0;}
        r::R_temp_2 => Ok(Val::Int(0)),
        r::R_create_table_args_1 => {
            // create_table_args ::= LP columnlist conslist_opt RP table_option_set
            // {上游 sqlite3EndTable——sltAST 在此组装表体}
            let cols = match rhs[1].take() {
                Val::TableElemList(l) => Some(l),
                Val::None => None,
                other => panic!("columnlist 取值错误 {other:?}"),
            };
            let cons = match rhs[2].take() {
                Val::None => None,
                Val::TableConstraintList(l) => Some(l),
                other => panic!("conslist_opt 取值错误 {other:?}"),
            };
            let bits = match rhs[4].take() {
                Val::None => None,
                Val::Int(b) => Some(b),
                other => panic!("table_option_set 取值错误 {other:?}"),
            };
            Ok(Val::CreateArgs(cols, cons, bits))
        }
        r::R_create_table_args_2 => {
            // create_table_args ::= AS select
            let sel = rhs[1].take_select();
            Ok(Val::CreateArgs(None, None, None).with_select(sel))
        }
        r::R_table_option_set_1 => Ok(Val::Int(0)),
        r::R_table_option_set_2 => Ok(Val::Int(rhs[0].as_int() | rhs[2].as_int())), // {A = X|Y;}
        r::R_table_option_set_3 => Ok(rhs[0].take()),
        r::R_table_option_1 => {
            // WITHOUT nm {rowid → TF_WithoutRowid, 否则 error}
            let name = rhs[1].take_sstr(aux);
            if name.text.eq_ignore_ascii_case("rowid") {
                Ok(Val::Int(1))
            } else {
                Err(ParseError::syntax(
                    name.span,
                    format!("unknown table option: {}", name.text),
                ))
            }
        }
        r::R_table_option_2 => {
            // nm {strict → TF_Strict, 否则 error}
            let name = rhs[0].take_sstr(aux);
            if name.text.eq_ignore_ascii_case("strict") {
                Ok(Val::Int(2))
            } else {
                Err(ParseError::syntax(
                    name.span,
                    format!("unknown table option: {}", name.text),
                ))
            }
        }
        r::R_columnname_1 => {
            // columnname ::= nm typetoken {sqlite3AddColumn}
            let name = rhs[0].take_sstr(aux);
            let ty = take_opt_type(rhs[1].take(), aux);
            Ok(Val::ColumnDef(ColumnDef { name, type_: ty, constraints: Vec::new(), span: Span::START }))
        }
        r::R_typetoken_1 => Ok(Val::None), // 空类型
        r::R_typetoken_2 | r::R_typetoken_3 => {
            // typename LP signed RP / typename LP signed COMMA signed RP
            let ty = take_type_name(rhs[0].take(), aux);
            let n = rhs[2].take_expr();
            let m = if rhs.len() > 4 { Some(rhs[4].take_expr()) } else { None };
            let mut ty = ty.unwrap_or_else(|| TypeName { text: String::new(), n: None, m: None, span: Span::START });
            ty.n = Some(*n);
            ty.m = m.map(|b| *b);
            Ok(Val::TypeName(ty))
        }
        r::R_typetoken_4 => Ok(rhs[0].take()), // typetoken ::= typename
        r::R_typename_1 => {
            // typename ::= typename ID|STRING {A.n=Y.n+(int)(Y.z-A.z);}
            let prev = match rhs[0].take() {
                Val::TypeName(t) => t,
                other => panic!("typename 累积取值错误 {other:?}"),
            };
            let t = rhs[1].take_tok();
            let span = Span::merge(prev.span, t.span(aux.src));
            let text = aux.src[prev.span.start.offset..t.end].to_string();
            Ok(Val::TypeName(TypeName { text, n: prev.n, m: prev.m, span }))
        }
        r::R_typename_2 => {
            let t = rhs[0].take_tok();
            let span = t.span(aux.src);
            let text = t.text(aux.src).to_string();
            Ok(Val::TypeName(TypeName { text, n: None, m: None, span }))
        }
        r::R_scanpt_1 => Ok(Val::Pos(aux.look.start as u32)), // {A = yyLookaheadToken.z;}
        r::R_scantok_1 => Ok(Val::Tok(aux.look)),             // {A = yyLookaheadToken;}

        // ---- 列约束 ----
        r::R_ccons_1 => {
            // ccons ::= CONSTRAINT nm {pParse->u1.cr.constraintName = X;}
            aux.pending_constraint_name = Some(rhs[1].take_sstr(aux));
            Ok(Val::None)
        }
        r::R_ccons_2 => {
            // DEFAULT scantok term {sqlite3AddDefaultValue(pParse,X,A.z,...)}
            let start = match rhs[1].take() {
                Val::Pos(p) => p,
                other => panic!("DEFAULT scantok 取值错误 {other:?}"),
            };
            let e = rhs[2].take_expr();
            let mut span = e.span;
            span.start = Pos::from_offset(aux.src, start as usize);
            let inner = *e;
            Ok(constraint(ColumnConstraintKind::Default(inner), None, span, aux))
        }
        r::R_ccons_3 => {
            // DEFAULT LP expr RP
            let e = rhs[2].take_expr();
            let inner = *e;
            let span = inner.span;
            Ok(constraint(ColumnConstraintKind::Default(inner), None, span, aux))
        }
        r::R_ccons_4 => {
            // DEFAULT PLUS scantok term {直接取 X}
            let e = rhs[3].take_expr();
            let inner = *e;
            let span = inner.span;
            Ok(constraint(ColumnConstraintKind::Default(inner), None, span, aux))
        }
        r::R_ccons_5 => {
            // DEFAULT MINUS scantok term {TK_UMINUS}
            let e = rhs[3].take_expr();
            let span = e.span;
            Ok(constraint(
                ColumnConstraintKind::Default(*Expr::unary(EOp::Uminus, span, *e)),
                None,
                span,
                aux,
            ))
        }
        r::R_ccons_6 => {
            // DEFAULT scantok ID|INDEXED {TK_STRING + ExprIdToTrueFalse}
            let t = rhs[2].take_tok();
            let text = t.dequote(aux.src);
            let span = t.span(aux.src);
            let op = if text.eq_ignore_ascii_case("true") || text.eq_ignore_ascii_case("false") {
                EOp::TrueFalse
            } else {
                EOp::String
            };
            Ok(constraint(
                ColumnConstraintKind::Default(Expr::leaf(op, span).with_tok(SStr::new(text, span))),
                None,
                span,
                aux,
            ))
        }
        r::R_ccons_7 => {
            // NOT NULL onconf {sqlite3AddNotNull(pParse, R);}
            let on = rhs[2].as_int();
            Ok(constraint(ColumnConstraintKind::NotNull, Some(on), Span::START, aux))
        }
        r::R_ccons_8 => {
            // PRIMARY KEY sortorder onconf autoinc {sqlite3AddPrimaryKey(pParse,0,R,I,Z);}
            let sort = int_to_sortdir(rhs[2].as_int());
            let on = rhs[3].as_int();
            let autoinc = rhs[4].as_int() != 0;
            Ok(constraint(
                ColumnConstraintKind::Primary { autoincrement: autoinc, sort },
                Some(on),
                Span::START,
                aux,
            ))
        }
        r::R_ccons_9 => {
            // UNIQUE onconf {sqlite3CreateIndex(...UNIQUE)}
            let on = rhs[1].as_int();
            Ok(constraint(ColumnConstraintKind::Unique { sort: None }, Some(on), Span::START, aux))
        }
        r::R_ccons_10 => {
            // CHECK LP expr RP {sqlite3AddCheckConstraint}
            let e = rhs[2].take_expr();
            let span = e.span;
            Ok(constraint(ColumnConstraintKind::Check(*e), None, span, aux))
        }
        r::R_ccons_11 => {
            // REFERENCES nm eidlist_opt refargs {sqlite3CreateForeignKey(pParse,0,&T,TA,R);}
            let name = rhs[1].take_sstr(aux);
            let cols = rhs[2].take_opt_id_list();
            let packed = rhs[3].as_int();
            let name_span = name.span;
            Ok(constraint(
                ColumnConstraintKind::References(FkClause {
                    target: name,
                    columns: cols,
                    actions: decode_fk_actions(packed),
                    defer: None,
                }),
                None,
                name_span,
                aux,
            ))
        }
        r::R_ccons_12 => {
            // ccons ::= defer_subclause {sqlite3DeferForeignKey(pParse,D);}
            aux.pending_fk_defer = Some(rhs[0].as_int());
            Ok(Val::None)
        }
        r::R_ccons_13 => {
            // COLLATE ID|STRING {sqlite3AddCollateType(pParse, &C);}
            let c = rhs[2].take_sstr(aux);
            let span = c.span;
            Ok(constraint(ColumnConstraintKind::Collate(c), None, span, aux))
        }
        r::R_generated_1 => {
            // generated ::= LP expr RP {sqlite3AddGenerated(pParse,E,0);}
            let e = rhs[1].take_expr();
            let span = e.span;
            Ok(constraint(ColumnConstraintKind::Generated { expr: *e, stored: false }, None, span, aux))
        }
        r::R_generated_2 => {
            // generated ::= LP expr RP ID {sqlite3AddGenerated(pParse,E,&TYPE);}
            let e = rhs[1].take_expr();
            let t = rhs[3].take_tok();
            let word = t.text(aux.src).to_ascii_lowercase();
            let span = e.span;
            if word == "stored" {
                Ok(constraint(ColumnConstraintKind::Generated { expr: *e, stored: true }, None, span, aux))
            } else if word == "virtual" {
                Ok(constraint(ColumnConstraintKind::Generated { expr: *e, stored: false }, None, span, aux))
            } else {
                Err(ParseError::syntax(
                    t.span(aux.src),
                    format!("unknown generated column storage type: {}", t.text(aux.src)),
                ))
            }
        }
        r::R_autoinc_1 => Ok(Val::Int(0)),
        r::R_autoinc_2 => Ok(Val::Int(1)), // AUTOINCR

        // ---- 外键 refargs ----
        r::R_refargs_1 => Ok(Val::Int(0)),
        r::R_refargs_2 => {
            // refargs ::= refargs refarg {A = (A & ~Y.mask) | Y.value;}
            // refarg 值打包：高 32 位 = mask，低 32 位 = value
            let a = rhs[0].as_int() as u64;
            let y = rhs[1].as_int() as u64;
            let mask = y >> 32;
            let value = y & 0xffff_ffff;
            Ok(Val::Int(((a & !mask) | value) as i64))
        }
        r::R_refarg_1 => Ok(Val::Int(0)), // MATCH nm：上游 value=0 mask=0（忽略）
        r::R_refarg_2 => Ok(Val::Int(((0xffu64 << 32) as i64) | rhs[2].as_int())), // ON INSERT
        r::R_refarg_3 => Ok(Val::Int(((0xff00u64 << 32) as i64) | (rhs[2].as_int() << 8))), // ON DELETE
        r::R_refarg_4 => Ok(Val::Int(((0xff0000u64 << 32) as i64) | (rhs[2].as_int() << 16))), // ON UPDATE
        r::R_refact_1 => Ok(Val::Int(1)), // SET NULL    {OE_SetNull}
        r::R_refact_2 => Ok(Val::Int(2)), // SET DEFAULT {OE_SetDflt}
        r::R_refact_3 => Ok(Val::Int(3)), // CASCADE     {OE_Cascade}
        r::R_refact_4 => Ok(Val::Int(4)), // RESTRICT    {OE_Restrict}
        r::R_refact_5 => Ok(Val::Int(0)), // NO ACTION   {OE_None}
        r::R_defer_subclause_1 | r::R_defer_subclause_2 => Ok(rhs[1].take()), // {A = X;}
        r::R_init_deferred_pred_opt_1 => Ok(Val::Int(0)),
        r::R_init_deferred_pred_opt_2 => Ok(Val::Int(1)), // INITIALLY DEFERRED
        r::R_init_deferred_pred_opt_3 => Ok(Val::Int(2)), // INITIALLY IMMEDIATE

        r::R_conslist_opt_1 => Ok(Val::None),
        r::R_tconscomma_1 => Ok(Val::None),
        r::R_tconscomma_2 => Ok(Val::None),
        r::R_tcons_1 => {
            // tcons ::= CONSTRAINT nm
            aux.pending_constraint_name = Some(rhs[1].take_sstr(aux));
            Ok(Val::None)
        }
        r::R_tcons_2 => {
            // PRIMARY KEY LP sortlist autoinc RP onconf
            let cols = rhs[3].take_expr_list();
            let autoinc = rhs[4].as_int() != 0;
            let on = rhs[6].as_int();
            let _ = autoinc;
            let name = aux.pending_constraint_name.take();
            let span = Span::START;
            Ok(Val::TableConstraint(TableConstraint::Primary {
                name,
                columns: cols,
                on_conflict: int_to_onconf(Some(on)),
                span,
            }))
        }
        r::R_tcons_3 => {
            // UNIQUE LP sortlist RP onconf
            let cols = rhs[3].take_expr_list();
            let on = rhs[5].as_int();
            let name = aux.pending_constraint_name.take();
            Ok(Val::TableConstraint(TableConstraint::Unique {
                name,
                columns: cols,
                on_conflict: int_to_onconf(Some(on)),
                span: Span::START,
            }))
        }
        r::R_tcons_4 => {
            // CHECK LP expr RP onconf
            let e = rhs[2].take_expr();
            let on = rhs[4].as_int();
            let span = e.span;
            let name = aux.pending_constraint_name.take();
            Ok(Val::TableConstraint(TableConstraint::Check {
                name,
                expr: *e,
                on_conflict: int_to_onconf(Some(on)),
                span,
            }))
        }
        r::R_tcons_5 => {
            // FOREIGN KEY LP eidlist RP REFERENCES nm eidlist_opt refargs defer_subclause_opt
            let cols = rhs[3].take_id_list();
            let name_t = rhs[5].take_sstr(aux);
            let fk_cols = rhs[6].take_opt_id_list();
            let packed = rhs[7].as_int();
            let defer = rhs[8].as_int();
            let name = aux.pending_constraint_name.take();
            Ok(Val::TableConstraint(TableConstraint::ForeignKey {
                name,
                columns: cols,
                fk: FkClause {
                    target: name_t,
                    columns: fk_cols,
                    actions: decode_fk_actions(packed),
                    defer: Some(int_to_fkdefer(defer)),
                },
                span: Span::START,
            }))
        }
        r::R_defer_subclause_opt_1 => Ok(Val::Int(0)),
        r::R_defer_subclause_opt_2 => Ok(rhs[0].take()),
        r::R_onconf_1 => Ok(Val::Int(0)), // {A = OE_Default;}
        r::R_onconf_2 => Ok(rhs[2].take()),
        r::R_orconf_1 => Ok(Val::Int(0)),
        r::R_orconf_2 => Ok(rhs[1].take()),
        r::R_resolvetype_1 => Ok(Val::Int(4)), // IGNORE {OE_Ignore}
        r::R_resolvetype_2 => Ok(Val::Int(5)), // REPLACE {OE_Replace}
        r::R_resolvetype_3 => Ok(rhs[0].take()), // resolvetype ::= raisetype


        // ---- DROP / CREATE VIEW / select 头 ----
        r::R_cmd_7 => {
            // cmd ::= DROP TABLE ifexists fullname {sqlite3DropTable(pParse, X, 0, E);}
            let (db, name) = take_fullname(rhs[3].take(), aux);
            Ok(cmd(SltCmd::Drop(Box::new(Drop {
                kind: DropKind::Table,
                if_exists: rhs[2].as_int() != 0,
                db,
                name: name.unwrap_or_else(|| SStr::new("", Span::START)),
                span: Span::START,
            }))))
        }
        r::R_ifexists_1 => Ok(Val::Int(1)),
        r::R_ifexists_2 => Ok(Val::Int(0)),
        r::R_cmd_8 => {
            // cmd ::= createkw temp VIEW ifnotexists nm dbnm eidlist_opt AS select
            let name = rhs[4].take_sstr(aux);
            let db = opt_sstr(&rhs[5], aux);
            let cols = rhs[6].take_opt_id_list();
            let sel = rhs[8].take_select();
            let span = Span::merge(name.span, sel.span);
            Ok(cmd(SltCmd::CreateView(Box::new(CreateView {
                temp: rhs[1].as_int() != 0,
                if_not_exists: rhs[3].as_int() != 0,
                db,
                name,
                columns: cols,
                select: sel,
                span,
            }))))
        }
        r::R_cmd_9 => {
            // cmd ::= DROP VIEW ifexists fullname
            let (db, name) = take_fullname(rhs[3].take(), aux);
            Ok(cmd(SltCmd::Drop(Box::new(Drop {
                kind: DropKind::View,
                if_exists: rhs[2].as_int() != 0,
                db,
                name: name.unwrap_or_else(|| SStr::new("", Span::START)),
                span: Span::START,
            }))))
        }
        r::R_cmd_10 => Ok(rhs[0].take()), // cmd ::= select

        r::R_select_1 => {
            // select ::= WITH wqlist selectnowith {attachWithToSelect}
            let mut sel = *rhs[2].take_select();
            let w = take_with(rhs[1].take());
            sel.with = Some(Box::new(With { recursive: false, ..*w }));
            Ok(Val::Select(Box::new(sel)))
        }
        r::R_select_2 => {
            let mut sel = *rhs[2].take_select();
            let w = take_with(rhs[1].take());
            sel.with = Some(Box::new(With { recursive: true, ..*w }));
            Ok(Val::Select(Box::new(sel)))
        }
        r::R_select_3 => Ok(rhs[0].take()),

        r::R_selectnowith_1 => {
            // selectnowith ::= selectnowith multiselect_op oneselect
            // {pRhs->op = Y; pRhs->pPrior = A;}
            let lhs = *rhs[0].take_select();
            let op = rhs[1].as_int();
            let mut rs = *rhs[2].take_select();
            rs.prior = Some(Box::new(lhs));
            rs.op = Some(int_to_compound(op));
            rs.all = op == 2;
            Ok(Val::Select(Box::new(rs)))
        }
        r::R_selectnowith_2 => Ok(rhs[0].take()), // selectnowith ::= oneselect
        r::R_multiselect_op_1 => Ok(Val::Int(1)), // UNION
        r::R_multiselect_op_2 => Ok(Val::Int(2)), // UNION ALL {A = TK_ALL;}
        r::R_multiselect_op_3 => {
            // EXCEPT|INTERSECT {A = @OP;}
            Ok(Val::Int(match name_of(&rhs[0], aux) {
                "EXCEPT" => 3,
                _ => 4,
            }))
        }

        r::R_oneselect_1 => {
            let mut sel = Select::empty(Span::START);
            apply_distinct(&mut sel, rhs[1].as_int());
            sel.cols = rhs[2].take_expr_list();
            sel.from = rhs[3].take_opt_src_list();
            sel.where_ = take_opt_boxed_expr(&mut rhs[4]);
            sel.group_by = take_opt_expr_list(&mut rhs[5]);
            sel.having = take_opt_boxed_expr(&mut rhs[6]);
            sel.order_by = take_opt_expr_list(&mut rhs[7]);
            let (limit, offset) = take_limit(rhs[8].take());
            sel.limit = limit;
            sel.offset = offset;
            Ok(Val::Select(Box::new(sel)))
        }
        r::R_oneselect_2 => {
            let mut sel = Select::empty(Span::START);
            apply_distinct(&mut sel, rhs[1].as_int());
            sel.cols = rhs[2].take_expr_list();
            sel.from = rhs[3].take_opt_src_list();
            sel.where_ = take_opt_boxed_expr(&mut rhs[4]);
            sel.group_by = take_opt_expr_list(&mut rhs[5]);
            sel.having = take_opt_boxed_expr(&mut rhs[6]);
            sel.window_defs = take_window_defs(rhs[7].take(), aux);
            sel.order_by = take_opt_expr_list(&mut rhs[8]);
            let (limit, offset) = take_limit(rhs[9].take());
            sel.limit = limit;
            sel.offset = offset;
            Ok(Val::Select(Box::new(sel)))
        }
        r::R_values_1 => {
            // values ::= VALUES LP nexprlist RP {SelectNew(X, … SF_Values)}
            let row = rhs[2].take_expr_list();
            let mut sel = Select::empty(Span::START);
            sel.values = Some(vec![row.clone()]);
            sel.cols = row;
            Ok(Val::Select(Box::new(sel)))
        }
        r::R_oneselect_3 => Ok(rhs[0].take()), // oneselect ::= mvalues
        r::R_mvalues_1 | r::R_mvalues_2 => {
            // … COMMA LP nexprlist RP {sqlite3MultiValues(pParse, A, Y);}
            let mut sel = *rhs[0].take_select();
            let row = rhs[3].take_expr_list();
            if let Some(rows) = sel.values.as_mut() {
                rows.push(row);
            }
            Ok(Val::Select(Box::new(sel)))
        }
        r::R_distinct_1 => Ok(Val::Int(1)), // DISTINCT {SF_Distinct}
        r::R_distinct_2 => Ok(Val::Int(2)), // ALL {SF_All}
        r::R_distinct_3 => Ok(Val::Int(0)),

        // ---- SELECT 列/来源 ----
        r::R_sclp_1 => Ok(Val::None),                    // sclp ::= （空）{A = 0;}
        r::R_sclp_2 => Ok(rhs[0].take()), // sclp ::= selcollist COMMA
        r::R_selcollist_1 => {
            // sclp scanpt(B) expr scanpt(Z) as(Y)
            let mut list = rhs[0].take_expr_list();
            let b = take_pos(&rhs[1]);
            let e = rhs[2].take_expr();
            let z = take_pos(&rhs[3]);
            let as_tok = take_opt_tok(&mut rhs[4], aux);
            list.push(Elem {
                expr: *e,
                name: as_tok.map(|t| sstr_of(&t, aux)),
                text_span: Some(Span::from_offsets(aux.src, b as usize, z as usize)),
                sort_order: None,
                sort_nulls: None,
                sorter_ref: false,
            });
            Ok(Val::ExprList(list))
        }
        r::R_selcollist_2 => {
            // sclp scanpt STAR {TK_ASTERISK}
            let mut list = rhs[0].take_expr_list();
            let star = Expr::leaf(EOp::Asterisk, star_span(&rhs[1], aux));
            list.append(star);
            Ok(Val::ExprList(list))
        }
        r::R_selcollist_3 => {
            // sclp scanpt nm DOT STAR {TK_DOT(TK_ID, TK_ASTERISK)}
            let mut list = rhs[0].take_expr_list();
            let nm = rhs[2].take_tok();
            let nm_span = nm.span(aux.src);
            let star = Expr::leaf(EOp::Asterisk, star_span(&rhs[4], aux));
            let left = Expr::leaf(EOp::Id, nm_span).with_tok(SStr::new(nm.dequote(aux.src), nm_span));
            let dot = Expr::binary(EOp::Dot, Span::merge(nm_span, star.span), left, star);
            list.append(dot);
            Ok(Val::ExprList(list))
        }
        r::R_as_1 => Ok(rhs[1].take()), // AS nm
        r::R_as_2 => Ok(Val::None),     // （空）
        r::R_as_3 => Ok(rhs[0].take()), // as ::= ID|STRING

        r::R_from_1 => Ok(Val::None),
        r::R_from_2 => Ok(rhs[1].take()), // FROM seltablist（ShiftJoinType 见 DEVIATIONS D-4）
        r::R_stl_prefix_1 => {
            // stl_prefix ::= seltablist joinop {A->a[A->nSrc-1].fg.jointype = Y;}
            let mut src = rhs[0].take_src_list();
            let jt = rhs[1].as_int();
            if let Some(last) = src.items.last_mut() {
                last.jointype = JoinFlags(jt as u32);
            }
            Ok(Val::SrcList(src))
        }
        r::R_stl_prefix_2 => Ok(Val::None),
        r::R_seltablist_1 => {
            let mut src = rhs[0].take_opt_src_list().unwrap_or_default();
            let nm_tok = take_opt_tok(&mut rhs[1], aux);
            let dbnm = take_opt_tok(&mut rhs[2], aux);
            let (db, table) = split_dbnm(nm_tok, dbnm, aux);
            let alias = take_opt_tok(&mut rhs[3], aux).map(|t| sstr_of(&t, aux));
            let (on, using) = take_on_using(rhs[4].take());
            src.items.push(SrcItem {
                db,
                table,
                alias,
                select: None,
                on,
                using,
                jointype: JoinFlags::default(),
                not_indexed: false,
                indexed_by: None,
                func_args: None,
            });
            Ok(Val::SrcList(src))
        }
        r::R_seltablist_2 => {
            let mut src = rhs[0].take_opt_src_list().unwrap_or_default();
            let nm_tok = take_opt_tok(&mut rhs[1], aux);
            let dbnm = take_opt_tok(&mut rhs[2], aux);
            let (db, table) = split_dbnm(nm_tok, dbnm, aux);
            let alias = take_opt_tok(&mut rhs[3], aux).map(|t| sstr_of(&t, aux));
            let (idx, notidx) = match rhs[4].take() {
                Val::IndexedBy(i, n) => (i, n),
                Val::None => (None, false),
                other => panic!("indexed_by 取值错误 {other:?}"),
            };
            let (on, using) = take_on_using(rhs[5].take());
            src.items.push(SrcItem {
                db,
                table,
                alias,
                select: None,
                on,
                using,
                jointype: JoinFlags::default(),
                not_indexed: notidx,
                indexed_by: idx,
                func_args: None,
            });
            Ok(Val::SrcList(src))
        }
        r::R_seltablist_3 => {
            // nm dbnm LP exprlist RP — 表值函数
            let mut src = rhs[0].take_opt_src_list().unwrap_or_default();
            let nm_tok = take_opt_tok(&mut rhs[1], aux);
            let dbnm = take_opt_tok(&mut rhs[2], aux);
            let (db, table) = split_dbnm(nm_tok, dbnm, aux);
            let args = rhs[4].take_expr_list();
            let alias = take_opt_tok(&mut rhs[6], aux).map(|t| sstr_of(&t, aux));
            let (on, using) = take_on_using(rhs[7].take());
            src.items.push(SrcItem {
                db,
                table,
                alias,
                select: None,
                on,
                using,
                jointype: JoinFlags::default(),
                not_indexed: false,
                indexed_by: None,
                func_args: Some(args),
            });
            Ok(Val::SrcList(src))
        }
        r::R_seltablist_4 => {
            let mut src = rhs[0].take_opt_src_list().unwrap_or_default();
            let sel = rhs[2].take_select();
            let alias = take_opt_tok(&mut rhs[4], aux).map(|t| sstr_of(&t, aux));
            let (on, using) = take_on_using(rhs[5].take());
            src.items.push(SrcItem {
                db: None,
                table: None,
                alias,
                select: Some(sel),
                on,
                using,
                jointype: JoinFlags::default(),
                not_indexed: false,
                indexed_by: None,
                func_args: None,
            });
            Ok(Val::SrcList(src))
        }
        r::R_seltablist_5 => {
            // LP seltablist RP as on_using — 括号来源列表包成子查询（SF_NestedFrom）
            let mut src = rhs[0].take_opt_src_list().unwrap_or_default();
            let inner = rhs[2].take_src_list();
            let alias = take_opt_tok(&mut rhs[4], aux).map(|t| sstr_of(&t, aux));
            let (on, using) = take_on_using(rhs[5].take());
            let mut sub = Select::empty(Span::START);
            sub.from = Some(inner);
            src.items.push(SrcItem {
                db: None,
                table: None,
                alias,
                select: Some(Box::new(sub)),
                on,
                using,
                jointype: JoinFlags::default(),
                not_indexed: false,
                indexed_by: None,
                func_args: None,
            });
            Ok(Val::SrcList(src))
        }
        r::R_dbnm_1 => Ok(Val::None),
        r::R_dbnm_2 => Ok(rhs[1].take()),
        r::R_fullname_1 | r::R_fullname_2 | r::R_xfullname_1 | r::R_xfullname_2
        | r::R_xfullname_3 | r::R_xfullname_4 => {
            // fullname/xfullname ::= nm [DOT nm] [AS nm]
            let nm_tok = take_opt_tok(&mut rhs[0], aux);
            let second = if rhs.len() > 1 { take_opt_tok(&mut rhs[1], aux) } else { None };
            let alias = if rhs.len() > 2 { take_opt_tok(&mut rhs[2], aux).map(|t| sstr_of(&t, aux)) } else { None };
            let (db, table) = split_dbnm(nm_tok, second, aux);
            Ok(Val::SrcList(SrcList {
                items: vec![SrcItem {
                    db,
                    table,
                    alias,
                    select: None,
                    on: None,
                    using: None,
                    jointype: JoinFlags::default(),
                    not_indexed: false,
                    indexed_by: None,
                    func_args: None,
                }],
            }))
        }
        r::R_joinop_1 => Ok(Val::Int(JoinFlags::INNER as i64)), // COMMA|JOIN {X = JT_INNER;}
        r::R_joinop_2 | r::R_joinop_3 | r::R_joinop_4 => {
            // JOIN_KW [nm [nm]] JOIN {sqlite3JoinType(pParse,&A,&B,&C);}
            let mut flags = 0u32;
            for v in rhs {
                if let Val::Tok(t) = v {
                    let w = t.text(aux.src).to_ascii_lowercase();
                    let f = match w.as_str() {
                        "inner" => JoinFlags::INNER,
                        "cross" => JoinFlags::CROSS,
                        "natural" => JoinFlags::NATURAL,
                        "left" => JoinFlags::LEFT,
                        "right" => JoinFlags::RIGHT,
                        "full" => JoinFlags::LEFT | JoinFlags::RIGHT | JoinFlags::OUTER,
                        "outer" => JoinFlags::OUTER,
                        "join" => continue,
                        _ => {
                            return Err(ParseError::syntax(
                                t.span(aux.src),
                                format!("unknown join type: {w}"),
                            ))
                        }
                    };
                    flags |= f;
                }
            }
            Ok(Val::Int(flags as i64))
        }
        r::R_on_using_1 => {
            let e = rhs[1].take_expr();
            Ok(Val::OnUsing(Some(e), None))
        }
        r::R_on_using_2 => {
            let ids = rhs[2].take_id_list();
            Ok(Val::OnUsing(None, Some(ids)))
        }
        r::R_on_using_3 => Ok(Val::OnUsing(None, None)),
        r::R_indexed_opt_1 => Ok(Val::None),
        r::R_indexed_opt_2 => Ok(rhs[0].take()), // indexed_opt ::= indexed_by
        r::R_indexed_by_1 => {
            let n = rhs[2].take_sstr(aux);
            Ok(Val::IndexedBy(Some(n), false))
        }
        r::R_indexed_by_2 => Ok(Val::IndexedBy(None, true)), // NOT INDEXED

        // ---- ORDER BY / GROUP / LIMIT ----
        r::R_orderby_opt_1 => Ok(Val::None),
        r::R_orderby_opt_2 => Ok(rhs[2].take()),
        r::R_sortlist_1 | r::R_sortlist_2 => {
            let (base, prev) = if rule == r::R_sortlist_1 { (2usize, true) } else { (0usize, false) };
            let mut list = if prev { rhs[0].take_expr_list() } else { ExprList::new() };
            let e = rhs[base].take_expr();
            let so = rhs[base + 1].as_int();
            let ns = rhs[base + 2].as_int();
            list.push(Elem {
                expr: *e,
                name: None,
                text_span: None,
                sort_order: int_to_sortdir(so),
                sort_nulls: int_to_nulls(ns),
                sorter_ref: false,
            });
            Ok(Val::ExprList(list))
        }
        r::R_sortorder_1 => Ok(Val::Int(0)), // ASC {SQLITE_SO_ASC}
        r::R_sortorder_2 => Ok(Val::Int(1)), // DESC
        r::R_sortorder_3 => Ok(Val::Int(2)), // UNDEFINED
        r::R_nulls_1 => Ok(Val::Int(0)),     // NULLS FIRST {SQLITE_SO_ASC}
        r::R_nulls_2 => Ok(Val::Int(1)),     // NULLS LAST {SQLITE_SO_DESC}
        r::R_nulls_3 => Ok(Val::Int(2)),
        r::R_groupby_opt_1 => Ok(Val::None),
        r::R_groupby_opt_2 => Ok(rhs[2].take()),
        r::R_having_opt_1 => Ok(Val::None),
        r::R_having_opt_2 => Ok(rhs[1].take()),
        r::R_limit_opt_1 => Ok(Val::LimitPair(None, None)),
        r::R_limit_opt_2 => {
            let e = rhs[1].take_expr();
            Ok(Val::LimitPair(Some(e), None))
        }
        r::R_limit_opt_3 => {
            // LIMIT expr OFFSET expr {TK_LIMIT(X,Y)}
            let l = rhs[1].take_expr();
            let o = rhs[3].take_expr();
            Ok(Val::LimitPair(Some(l), Some(o)))
        }
        r::R_limit_opt_4 => {
            // LIMIT expr COMMA expr {TK_LIMIT(Y,X)}
            let y = rhs[1].take_expr();
            let x = rhs[3].take_expr();
            Ok(Val::LimitPair(Some(y), Some(x)))
        }

        // ---- DELETE / UPDATE / INSERT ----
        r::R_where_opt_1 => Ok(Val::None),
        r::R_where_opt_2 => Ok(rhs[1].take()),
        r::R_where_opt_ret_1 => Ok(Val::None),
        r::R_where_opt_ret_2 => Ok(rhs[1].take()),
        r::R_where_opt_ret_3 => {
            // RETURNING selcollist {sqlite3AddReturning(pParse,X); A = 0;}
            aux.pending_returning = Some(rhs[1].take_expr_list());
            Ok(Val::None)
        }
        r::R_where_opt_ret_4 => {
            // WHERE expr RETURNING selcollist（selcollist 在 rhs[3]）
            aux.pending_returning = Some(rhs[3].take_expr_list());
            Ok(rhs[1].take())
        }
        r::R_cmd_11 => {
            // cmd ::= with DELETE FROM xfullname indexed_opt where_opt_ret
            let (db, table) = take_fullname(rhs[3].take(), aux);
            let (idx, notidx) = match rhs[4].take() {
                Val::IndexedBy(i, n) => (i, n),
                Val::None => (None, false),
                other => panic!("indexed_opt 取值错误 {other:?}"),
            };
            let w = take_opt_boxed_expr(&mut rhs[5]);
            let returning = aux.pending_returning.take();
            let span = table.as_ref().map(|t| t.span).unwrap_or(Span::START);
            Ok(cmd(SltCmd::Delete(Box::new(Delete {
                replace_or: None,
                db,
                table: table.unwrap_or_else(|| SStr::new("", Span::START)),
                indexed_by: idx,
                not_indexed: notidx,
                where_: w,
                returning,
                span,
            }))))
        }
        r::R_cmd_12 => {
            // cmd ::= with UPDATE orconf xfullname indexed_opt SET setlist from where_opt_ret
            let or = int_to_onconf(Some(rhs[2].as_int()));
            let (db, table) = take_fullname(rhs[3].take(), aux);
            let (idx, notidx) = match rhs[4].take() {
                Val::IndexedBy(i, n) => (i, n),
                Val::None => (None, false),
                other => panic!("indexed_opt 取值错误 {other:?}"),
            };
            let sets = rhs[6].take_expr_list();
            let from = rhs[7].take_opt_src_list();
            let w = match rhs[8].take() {
                Val::None => None,
                Val::Expr(e) => Some(e),
                other => panic!("where_opt_ret 取值错误 {other:?}"),
            };
            let returning = aux.pending_returning.take();
            let span = table.as_ref().map(|t| t.span).unwrap_or(Span::START);
            Ok(cmd(SltCmd::Update(Box::new(Update {
                replace_or: or,
                db,
                table: table.unwrap_or_else(|| SStr::new("", Span::START)),
                indexed_by: idx,
                not_indexed: notidx,
                sets,
                from,
                where_: w,
                returning,
                span,
            }))))
        }
        r::R_setlist_1 | r::R_setlist_3 => {
            let (base, prev) = if rule == r::R_setlist_1 { (2usize, true) } else { (0usize, false) };
            let mut list = if prev { rhs[0].take_expr_list() } else { ExprList::new() };
            let nm = rhs[base].take_sstr(aux);
            let e = rhs[base + 2].take_expr();
            list.push(Elem {
                expr: *e,
                name: Some(nm),
                text_span: None,
                sort_order: None,
                sort_nulls: None,
                sorter_ref: false,
            });
            Ok(Val::ExprList(list))
        }
        r::R_setlist_2 | r::R_setlist_4 => {
            // … LP idlist RP EQ expr {sqlite3ExprListAppendVector}
            let (base, prev) = if rule == r::R_setlist_2 { (2usize, true) } else { (0usize, false) };
            let mut list = if prev { rhs[0].take_expr_list() } else { ExprList::new() };
            let ids = rhs[base].take_id_list();
            let e = rhs[base + 1].take_expr();
            for col in ids.items {
                list.push(Elem {
                    expr: (*e).clone(),
                    name: Some(col),
                    text_span: None,
                    sort_order: None,
                    sort_nulls: None,
                    sorter_ref: false,
                });
            }
            Ok(Val::ExprList(list))
        }
        r::R_cmd_13 => {
            // cmd ::= with insert_cmd INTO xfullname idlist_opt select upsert
            let ic = rhs[1].as_int();
            let (db, table) = take_fullname(rhs[3].take(), aux);
            let cols = rhs[4].take_opt_id_list();
            let source = rhs[5].take_select();
            let upsert = take_opt_upsert(rhs[6].take());
            let returning = aux.pending_returning.take();
            let span = table.as_ref().map(|t| t.span).unwrap_or(Span::START);
            Ok(cmd(SltCmd::Insert(Box::new(Insert {
                replace_or: int_to_onconf(if ic == 0 { None } else { Some(ic) }),
                db,
                table: table.unwrap_or_else(|| SStr::new("", Span::START)),
                columns: cols,
                source: Some(source),
                default_values: false,
                upsert,
                returning,
                span,
            }))))
        }
        r::R_cmd_14 => {
            let ic = rhs[1].as_int();
            let (db, table) = take_fullname(rhs[3].take(), aux);
            let cols = rhs[4].take_opt_id_list();
            let returning = aux.pending_returning.take();
            let span = table.as_ref().map(|t| t.span).unwrap_or(Span::START);
            Ok(cmd(SltCmd::Insert(Box::new(Insert {
                replace_or: int_to_onconf(if ic == 0 { None } else { Some(ic) }),
                db,
                table: table.unwrap_or_else(|| SStr::new("", Span::START)),
                columns: cols,
                source: None,
                default_values: true,
                upsert: None,
                returning,
                span,
            }))))
        }
        r::R_upsert_1 => Ok(Val::None),
        r::R_upsert_2 => {
            // upsert ::= RETURNING selcollist {A = 0; AddReturning}
            aux.pending_returning = Some(rhs[1].take_expr_list());
            Ok(Val::None)
        }
        r::R_upsert_3 => {
            // ON CONFLICT LP sortlist RP where_opt DO UPDATE SET setlist where_opt upsert(N)
            let target = rhs[3].take_expr_list();
            let tw = take_opt_boxed_expr(&mut rhs[5]);
            let sets = rhs[9].take_expr_list();
            let w = take_opt_boxed_expr(&mut rhs[10]);
            let next = take_opt_upsert(rhs[11].take());
            Ok(Val::Upsert(Box::new(Upsert {
                target: Some(target),
                target_where: tw,
                update: Some((sets, w)),
                next,
            })))
        }
        r::R_upsert_4 => {
            // ON CONFLICT LP sortlist RP where_opt DO NOTHING upsert(N)
            let target = rhs[3].take_expr_list();
            let tw = take_opt_boxed_expr(&mut rhs[5]);
            let next = take_opt_upsert(rhs[8].take());
            Ok(Val::Upsert(Box::new(Upsert { target: Some(target), target_where: tw, update: None, next })))
        }
        r::R_upsert_5 => {
            // upsert ::= ON CONFLICT DO NOTHING returning（returning 在 rhs[4]；空 → 不挂）
            if !matches!(rhs[4], Val::None) {
                aux.pending_returning = Some(rhs[4].take_expr_list());
            }
            Ok(Val::Upsert(Box::new(Upsert { target: None, target_where: None, update: None, next: None })))
        }
        r::R_upsert_6 => {
            // ON CONFLICT DO UPDATE SET setlist where_opt returning
            let sets = rhs[5].take_expr_list();
            let w = take_opt_boxed_expr(&mut rhs[6]);
            if !matches!(rhs[7], Val::None) {
                aux.pending_returning = Some(rhs[7].take_expr_list());
            }
            Ok(Val::Upsert(Box::new(Upsert { target: None, target_where: None, update: Some((sets, w)), next: None })))
        }
        r::R_returning_1 => {
            aux.pending_returning = Some(rhs[1].take_expr_list());
            Ok(Val::None)
        }
        r::R_returning_2 => Ok(Val::None),
        r::R_insert_cmd_1 => Ok(rhs[1].take()), // INSERT orconf {A = R;}
        r::R_insert_cmd_2 => Ok(Val::Int(5)),   // REPLACE {A = OE_Replace;}
        r::R_idlist_opt_1 => Ok(Val::None),
        r::R_idlist_opt_2 => Ok(rhs[1].take()),
        r::R_idlist_1 => {
            let mut l = rhs[0].take_id_list();
            l.append(rhs[2].take_sstr(aux));
            Ok(Val::IdList(l))
        }
        r::R_idlist_2 => {
            let mut l = IdList::default();
            l.append(rhs[0].take_sstr(aux));
            Ok(Val::IdList(l))
        }


        // ---- 表达式 ----
        r::R_expr_1 => {
            // expr ::= LP expr RP
            let e = rhs[1].take_expr();
            Ok(Val::Expr(e))
        }
        r::R_expr_2 => {
            // expr ::= ID|INDEXED|JOIN_KW {tokenExpr(pParse,@X,X)}
            let t = rhs[0].take_tok();
            Ok(val_expr(Expr::leaf(EOp::Id, t.span(aux.src)).with_tok(sstr_of(&t, aux))))
        }
        r::R_expr_3 => {
            // expr ::= nm DOT nm {TK_DOT(TK_ID, TK_ID)}
            let a = rhs[0].take_tok();
            let b = rhs[2].take_tok();
            let (sa, sb) = (a.span(aux.src), b.span(aux.src));
            let l = Expr::leaf(EOp::Id, sa).with_tok(sstr_of(&a, aux));
            let r2 = Expr::leaf(EOp::Id, sb).with_tok(sstr_of(&b, aux));
            Ok(val_expr(Expr::binary(EOp::Dot, Span::merge(sa, sb), l, r2)))
        }
        r::R_expr_4 => {
            // expr ::= nm DOT nm DOT nm {TK_DOT(TK_ID, TK_DOT(TK_ID,TK_ID))}
            let a = rhs[0].take_tok();
            let b = rhs[2].take_tok();
            let c = rhs[4].take_tok();
            let (sa, sb, sc) = (a.span(aux.src), b.span(aux.src), c.span(aux.src));
            let l = Expr::leaf(EOp::Id, sa).with_tok(sstr_of(&a, aux));
            let m = Expr::leaf(EOp::Id, sb).with_tok(sstr_of(&b, aux));
            let r2 = Expr::leaf(EOp::Id, sc).with_tok(sstr_of(&c, aux));
            let inner = Expr::binary(EOp::Dot, Span::merge(sb, sc), m, r2);
            Ok(val_expr(Expr::binary(EOp::Dot, Span::merge(sa, sc), l, inner)))
        }
        r::R_term_1 => {
            // term ::= NULL|FLOAT|BLOB {tokenExpr(pParse,@X,X)}
            let t = rhs[0].take_tok();
            let op = match t.text(aux.src).to_ascii_uppercase().as_str() {
                "NULL" => EOp::Null,
                _ => {
                    let raw = t.text(aux.src);
                    if raw.starts_with('x') || raw.starts_with('X') {
                        EOp::Blob
                    } else {
                        EOp::Float
                    }
                }
            };
            Ok(val_expr(Expr::leaf(op, t.span(aux.src)).with_tok(sstr_of(&t, aux))))
        }
        r::R_term_2 => {
            // term ::= STRING {tokenExpr(TK_STRING)}
            let t = rhs[0].take_tok();
            Ok(val_expr(Expr::leaf(EOp::String, t.span(aux.src)).with_tok(sstr_of(&t, aux))))
        }
        r::R_term_3 => {
            // term ::= INTEGER {sqlite3ExprAlloc(TK_INTEGER,&X,1)}
            let t = rhs[0].take_tok();
            Ok(val_expr(Expr::leaf(EOp::Integer, t.span(aux.src)).with_tok(sstr_of(&t, aux))))
        }
        r::R_expr_5 => {
            // expr ::= VARIABLE {#N 形态在非 nested 下报语法错误}
            let t = rhs[0].take_tok();
            let raw = t.text(aux.src);
            if raw.starts_with('#') && raw.len() >= 2 && raw.as_bytes()[1].is_ascii_digit() {
                return Err(ParseError::syntax(t.span(aux.src), format!("near \"{raw}\": syntax error")));
            }
            Ok(val_expr(Expr::leaf(EOp::Variable, t.span(aux.src)).with_tok(sstr_of(&t, aux))))
        }
        r::R_expr_6 => {
            // expr ::= expr COLLATE ID|STRING {sqlite3ExprAddCollateToken}
            let e = rhs[0].take_expr();
            let c = rhs[2].take_sstr(aux);
            let span = Span::merge(e.span, c.span);
            Ok(val_expr(Expr::binary(EOp::Collate, span, *e, Expr::leaf(EOp::Id, c.span).with_tok(c))))
        }
        r::R_expr_7 => {
            // expr ::= CAST LP expr AS typetoken RP {TK_CAST, zToken=type}
            let e = rhs[2].take_expr();
            let ty = take_type_name(rhs[4].take(), aux);
            let span = e.span;
            let mut out = Expr::unary(EOp::Cast, span, *e);
            if let Some(ty) = ty {
                out.tok = Some(SStr::new(ty.text, ty.span));
            }
            Ok(Val::Expr(out))
        }
        r::R_expr_8 | r::R_expr_9 | r::R_expr_10 | r::R_expr_11 | r::R_expr_12 | r::R_expr_13 => {
            // 函数调用族 {sqlite3ExprFunction(Y,&X,D) [+OrderBy] [+WindowAttach] / STAR}
            //
            // `R_expr_9`/`R_expr_12` 是 `... exprlist ORDER BY sortlist ...`：
            // RHS 里有 **两个** ExprList，第二个才是 sortlist。旧实现靠
            // `sorter_ref` 区分，但 sortlist 动作从不置该位，于是 sortlist
            // 覆盖了参数表（`sum(x ORDER BY y)` 变成 `sum(y)`）。这里按规则号
            // 取列表，并给 sortlist 项标记 sorter_ref（函数内 ORDER BY 口径）。
            let fn_tok = rhs[0].take_tok();
            let fname = sstr_of(&fn_tok, aux);
            let mut distinct = false;
            for v in rhs.iter() {
                if matches!(v, Val::Int(n) if *n == 1) {
                    distinct = true;
                }
            }
            let mut lists: Vec<ExprList> = rhs
                .iter()
                .filter_map(|v| match v {
                    Val::ExprList(l) => Some(l.clone()),
                    _ => None,
                })
                .collect();
            let mut order = if matches!(rule, r::R_expr_9 | r::R_expr_12) {
                lists.pop()
            } else {
                None
            };
            if let Some(order) = &mut order {
                for item in &mut order.items {
                    item.sorter_ref = true;
                }
            }
            let args = lists.into_iter().next();
            let span = fname.span;
            let mut e = Expr::leaf(EOp::Function, span).with_tok(fname);
            match (args, order) {
                (Some(mut a), Some(mut o)) => {
                    a.items.append(&mut o.items);
                    e.args = Some(a);
                }
                (Some(a), None) => e.args = Some(a),
                (None, _) => e.args = Some(ExprList::new()),
            }
            if distinct {
                e.distinct = true;
            }
            // `f(*)`（count(*)/sum(*) 等）：sqlite3 在 Expr 上置 EP_Star；
            // num 是 op 专属标志袋（RAISE 用 OE 码），这里记 1 = star。
            // 该信息无法从空 exprlist 推出（`count()` 与 `count(*)` 同为
            // 空参数），必须在语法动作里保留。
            if matches!(rule, r::R_expr_10 | r::R_expr_13) {
                e.num = Some(1);
            }
            // filter/over 挂载（filter_over 值在右端）
            let last = rhs.last().unwrap();
            if let Val::FilterOver(f, w) = last {
                if let Some(f) = f {
                    e.filter = Some(f.clone());
                }
                if let Some(w) = w {
                    e.window = Some(w.clone());
                }
            }
            Ok(val_expr(e))
        }
        r::R_term_4 => {
            // term ::= CTIME_KW {sqlite3ExprFunction(0,&OP,0)}
            let t = rhs[0].take_tok();
            Ok(val_expr(Expr::leaf(EOp::CtimeKw, t.span(aux.src)).with_tok(sstr_of(&t, aux))))
        }
        r::R_expr_14 => {
            // expr ::= LP nexprlist COMMA expr RP {TK_VECTOR}
            let mut list = rhs[1].take_expr_list();
            let e = rhs[3].take_expr();
            let span = e.span;
            list.append(*e);
            Ok(val_expr(Expr::leaf(EOp::Vector, span).with_args(list)))
        }
        r::R_expr_15 => {
            // expr ::= expr AND expr {sqlite3ExprAnd(pParse,A,Y)}
            let l = rhs[0].take_expr();
            let r2 = rhs[2].take_expr();
            let span = Span::merge(l.span, r2.span);
            Ok(val_expr(Expr::binary(EOp::And, span, *l, *r2)))
        }
        r::R_expr_16 => {
            // expr ::= expr OR expr
            let l = rhs[0].take_expr();
            let r2 = rhs[2].take_expr();
            let span = Span::merge(l.span, r2.span);
            Ok(val_expr(Expr::binary(EOp::Or, span, *l, *r2)))
        }
        r::R_expr_17 | r::R_expr_18 | r::R_expr_19 | r::R_expr_20 | r::R_expr_21 | r::R_expr_22 => {
            // 二元算符（MT：token 决定 @OP）
            let l = rhs[0].take_expr();
            let r2 = rhs[2].take_expr();
            let op = binop_of(&rhs[1], aux);
            let span = Span::merge(l.span, r2.span);
            Ok(val_expr(Expr::binary(op, span, *l, *r2)))
        }
        r::R_likeop_1 => {
            // likeop ::= NOT LIKE_KW|MATCH {A=X; A.n|=0x80000000;}
            // SQLite 把 GLOB/REGEXP 也词法为 TK_LIKE_KW，操作符种类靠 token
            // 原文区分（上游函数名取 &X 文本）；sltAST 以 "NOT <WORD>" 承载。
            let t = rhs[1].take_tok();
            let word = t.text(aux.src).to_ascii_uppercase();
            Ok(Val::SStr(SStr::new(format!("NOT {word}"), t.span(aux.src))))
        }
        r::R_likeop_2 => {
            // likeop ::= LIKE_KW|MATCH {A = X;}
            let t = rhs[0].take_tok();
            let word = t.text(aux.src).to_ascii_uppercase();
            Ok(Val::SStr(SStr::new(word, t.span(aux.src))))
        }
        r::R_expr_23 | r::R_expr_24 => {
            // expr likeop expr [ESCAPE expr]：LIKE 家族按上游实现为 infix 函数
            let l = rhs[0].take_expr();
            let opv = match rhs[1].take() {
                Val::SStr(s) => s,
                other => panic!("likeop 取值错误 {other:?}"),
            };
            let (not, opname) = match opv.text.strip_prefix("NOT ") {
                Some(rest) => (true, rest.to_string()),
                None => (false, opv.text.clone()),
            };
            let r2 = rhs[2].take_expr();
            let mut span = Span::merge(l.span, r2.span);
            let mut list = ExprList::new();
            // 上游参数序 [Y(rhs), A(lhs), E(escape)]（likeFunc(argv) 约定）
            list.append(*r2);
            list.append(*l);
            if r::RULE_TEXT[rule as usize].contains("ESCAPE") {
                let esc = rhs[4].take_expr();
                span = Span::merge(span, esc.span);
                list.append(*esc);
            }
            let mut e = Expr::leaf(EOp::from_like_name(&opname), span).with_tok(SStr::new(opname, span));
            e.args = Some(list);
            if not {
                let inner = e;
                e = *Expr::unary(EOp::Not, span, inner);
            }
            Ok(Val::Expr(Box::new(e)))
        }
        r::R_expr_25 => {
            // expr ::= expr ISNULL|NOTNULL
            let l = rhs[0].take_expr();
            let op = if name_of(&rhs[1], aux) == "ISNULL" { EOp::Isnull } else { EOp::Notnull };
            let span = l.span;
            Ok(Val::Expr(Expr::unary(op, span, *l)))
        }
        r::R_expr_26 => {
            // expr ::= expr NOT NULL {TK_NOTNULL}
            let l = rhs[0].take_expr();
            Ok(Val::Expr(Expr::unary(EOp::Notnull, l.span, *l)))
        }
        r::R_expr_27 | r::R_expr_28 | r::R_expr_29 | r::R_expr_30 => {
            // IS / IS NOT [DISTINCT FROM]：binaryToUnaryIfNull 语义
            let l = rhs[0].take_expr();
            // 右操作数位置随产生式而变（expr 是最后一个 rhs）：
            // IS expr=2 / IS NOT expr=3 / IS NOT DISTINCT FROM expr=5 /
            // IS DISTINCT FROM expr=4。
            let right_at = match rule {
                r::R_expr_27 => 2,
                r::R_expr_28 => 3,
                r::R_expr_29 => 5,
                _ => 4,
            };
            let r2 = rhs[right_at].take_expr();
            let isnot = matches!(rule, r::R_expr_28 | r::R_expr_30);
            let span = Span::merge(l.span, r2.span);
            let op = if isnot { EOp::Isnot } else { EOp::Is };
            let mut e = Expr::binary(op, span, *l, *r2);
            // binaryToUnaryIfNull：右部为 NULL → 折叠为一元
            if let Some(rr) = e.right.as_ref() {
                if rr.op == EOp::Null {
                    let left = e.left.take().unwrap();
                    e = *Expr::unary(if isnot { EOp::Notnull } else { EOp::Isnull }, span, *left);
                }
            }
            Ok(val_expr(e))
        }
        r::R_expr_31 => {
            // expr ::= NOT expr
            let e = rhs[1].take_expr();
            Ok(Val::Expr(Expr::unary(EOp::Not, e.span, *e)))
        }
        r::R_expr_32 => {
            // expr ::= BITNOT expr
            let e = rhs[1].take_expr();
            Ok(Val::Expr(Expr::unary(EOp::Bitnot, e.span, *e)))
        }
        r::R_expr_33 => {
            // expr ::= PLUS|MINUS expr {UPLUS/UMINUS（折叠已有 UPLUS）}
            let mut e = rhs[1].take_expr();
            let is_minus = name_of(&rhs[0], aux) == "MINUS";
            let target = if is_minus { EOp::Uminus } else { EOp::Uplus };
            if e.op == EOp::Uplus {
                e.op = target;
                Ok(Val::Expr(e))
            } else {
                let span = e.span;
                Ok(Val::Expr(Expr::unary(target, span, *e)))
            }
        }
        r::R_expr_34 => {
            // expr ::= expr PTR expr {TK_PTR → 函数形态（JSON 操作符）}
            let l = rhs[0].take_expr();
            let r2 = rhs[2].take_expr();
            let span = Span::merge(l.span, r2.span);
            Ok(val_expr(Expr::binary(EOp::Ptr, span, *l, *r2)))
        }
        r::R_between_op_1 => Ok(Val::Int(0)), // BETWEEN {A = 0;}
        r::R_between_op_2 => Ok(Val::Int(1)), // NOT BETWEEN {A = 1;}
        r::R_expr_35 => {
            // expr between_op expr AND expr {TK_BETWEEN, x.pList=[lo,hi], not 包 TK_NOT}
            let e = rhs[0].take_expr();
            let not = rhs[1].as_int() != 0;
            let lo = rhs[2].take_expr();
            let hi = rhs[4].take_expr();
            let span = Span::merge(e.span, hi.span);
            let mut list = ExprList::new();
            list.append(*lo);
            list.append(*hi);
            let mut be = Expr::leaf(EOp::Between, span);
            be.left = Some(e);
            be.args = Some(list);
            if not {
                let inner = be;
                be = *Expr::unary(EOp::Not, span, inner);
            }
            Ok(val_expr(be))
        }
        r::R_in_op_1 => Ok(Val::Int(0)),
        r::R_in_op_2 => Ok(Val::Int(1)),
        r::R_expr_36 => {
            // expr in_op LP exprlist RP — 上游含常量折叠/单元素特判（DEVIATIONS D-5）
            let l = rhs[0].take_expr();
            let not = rhs[1].as_int() != 0;
            let list = rhs[3].take_expr_list();
            let span = l.span;
            let mut e = build_in(*l, list, aux)?;
            if not {
                let inner = *e;
                e = Expr::unary(EOp::Not, span, inner);
            }
            Ok(Val::Expr(e))
        }
        r::R_expr_37 => {
            // expr ::= LP select RP {TK_SELECT + AddSelect}
            let sel = rhs[1].take_select();
            let span = sel.span;
            let mut e = Expr::leaf(EOp::Select, span);
            e.select = Some(sel);
            Ok(val_expr(e))
        }
        r::R_expr_38 => {
            // expr in_op LP select RP
            let l = rhs[0].take_expr();
            let not = rhs[1].as_int() != 0;
            let sel = rhs[3].take_select();
            let span = Span::merge(l.span, sel.span);
            let mut e = Expr::leaf(EOp::In, span);
            e.left = Some(l);
            e.select = Some(sel);
            if not {
                e = *Expr::unary(EOp::Not, span, e);
            }
            Ok(val_expr(e))
        }
        r::R_expr_39 => {
            // expr in_op nm dbnm paren_exprlist — 表值函数 IN
            let l = rhs[0].take_expr();
            let not = rhs[1].as_int() != 0;
            let nm_tok = take_opt_tok(&mut rhs[2], aux);
            let dbnm = take_opt_tok(&mut rhs[3], aux);
            let (db, table) = split_dbnm(nm_tok, dbnm, aux);
            let args = match rhs[4].take() {
                Val::None => None,
                Val::ExprList(l) => Some(l),
                other => panic!("paren_exprlist 取值错误 {other:?}"),
            };
            let mut src = SrcList::default();
            src.items.push(SrcItem {
                db,
                table,
                alias: None,
                select: None,
                on: None,
                using: None,
                jointype: JoinFlags::default(),
                not_indexed: false,
                indexed_by: None,
                func_args: args,
            });
            let mut sel = Select::empty(Span::START);
            sel.from = Some(src);
            let span = Span::merge(l.span, sel.span);
            let mut e = Expr::leaf(EOp::In, span);
            e.left = Some(l);
            e.select = Some(Box::new(sel));
            if not {
                e = *Expr::unary(EOp::Not, span, e);
            }
            Ok(val_expr(e))
        }
        r::R_expr_40 => {
            // expr ::= EXISTS LP select RP {TK_EXISTS + AddSelect}
            let sel = rhs[2].take_select();
            let span = sel.span;
            let mut e = Expr::leaf(EOp::Exists, span);
            e.select = Some(sel);
            Ok(val_expr(e))
        }
        r::R_expr_41 => {
            // CASE case_operand case_exprlist case_else END {TK_CASE, x.pList}
            let operand = take_opt_boxed_expr(&mut rhs[1]);
            let whens = rhs[2].take_expr_list();
            let else_ = take_opt_boxed_expr(&mut rhs[3]);
            let span = Span::START;
            let mut list = whens;
            if let Some(e) = else_ {
                list.append(*e);
            }
            let mut e = Expr::leaf(EOp::Case, span);
            e.left = operand;
            e.args = Some(list);
            Ok(val_expr(e))
        }
        r::R_case_exprlist_1 => {
            let mut l = rhs[0].take_expr_list();
            let w = rhs[2].take_expr();
            let t = rhs[4].take_expr();
            l.append(*w);
            l.append(*t);
            Ok(Val::ExprList(l))
        }
        r::R_case_exprlist_2 => {
            let mut l = ExprList::new();
            let w = rhs[1].take_expr();
            let t = rhs[3].take_expr();
            l.append(*w);
            l.append(*t);
            Ok(Val::ExprList(l))
        }
        r::R_case_else_1 => Ok(rhs[1].take()),
        r::R_case_else_2 => Ok(Val::None),
        r::R_case_operand_1 => Ok(Val::None),
        r::R_case_operand_2 => Ok(rhs[0].take()),
        r::R_exprlist_1 => Ok(Val::ExprList(ExprList::new())),
        r::R_nexprlist_1 => {
            let mut l = rhs[0].take_expr_list();
            let e = rhs[2].take_expr();
            l.append(*e);
            Ok(Val::ExprList(l))
        }
        r::R_nexprlist_2 => {
            let mut l = ExprList::new();
            let e = rhs[0].take_expr();
            l.append(*e);
            Ok(Val::ExprList(l))
        }
        r::R_paren_exprlist_1 => Ok(Val::None),
        r::R_paren_exprlist_2 => Ok(rhs[1].take()),

        // ---- CREATE INDEX / VACUUM / PRAGMA ----
        r::R_cmd_15 => {
            // createkw uniqueflag INDEX ifnotexists nm dbnm ON nm LP sortlist RP where_opt
            let name = rhs[4].take_sstr(aux);
            let table = rhs[7].take_sstr(aux);
            let cols = rhs[9].take_expr_list();
            let w = take_opt_boxed_expr(&mut rhs[11]);
            let span = name.span;
            Ok(cmd(SltCmd::CreateIndex(Box::new(CreateIndex {
                unique: rhs[1].as_int() != 0,
                if_not_exists: rhs[3].as_int() != 0,
                db: opt_sstr(&rhs[5], aux),
                name,
                table,
                columns: cols,
                where_: w,
                span,
            }))))
        }
        r::R_uniqueflag_1 => Ok(Val::Int(1)), // UNIQUE {OE_Abort}
        r::R_uniqueflag_2 => Ok(Val::Int(0)),
        r::R_eidlist_opt_1 => Ok(Val::None),
        r::R_eidlist_opt_2 => Ok(rhs[1].take()),
        r::R_eidlist_1 | r::R_eidlist_2 => {
            // eidlist ::= eidlist COMMA nm collate sortorder / nm collate sortorder
            // {parserAddExprIdListTerm：hasCollate/sortOrder 非默认 → 上游报错}
            let (base, prev) = if rule == r::R_eidlist_1 { (2usize, true) } else { (0usize, false) };
            let mut ids = if prev { rhs[0].take_id_list() } else { IdList::default() };
            let nm = rhs[base].take_sstr(aux);
            let has_collate = rhs[base + 1].as_int() != 0;
            let sort = rhs[base + 2].as_int();
            if has_collate || sort != 2 {
                return Err(ParseError::syntax(
                    nm.span,
                    format!("syntax error after column name \"{}\"", nm.text),
                ));
            }
            ids.append(nm);
            Ok(Val::IdList(ids))
        }
        r::R_collate_1 => Ok(Val::Int(0)),
        r::R_collate_2 => Ok(Val::Int(1)),
        r::R_cmd_16 => {
            // cmd ::= DROP INDEX ifexists fullname {sqlite3DropIndex}
            let (db, name) = take_fullname(rhs[3].take(), aux);
            Ok(cmd(SltCmd::Drop(Box::new(Drop {
                kind: DropKind::Index,
                if_exists: rhs[2].as_int() != 0,
                db,
                name: name.unwrap_or_else(|| SStr::new("", Span::START)),
                span: Span::START,
            }))))
        }
        r::R_cmd_17 => {
            // cmd ::= VACUUM vinto {sqlite3Vacuum(pParse,0,Y);}
            let into = take_opt_boxed_expr(&mut rhs[1]);
            Ok(cmd(SltCmd::Vacuum { db: None, into: into.map(|b| *b) }))
        }
        r::R_cmd_18 => {
            // cmd ::= VACUUM nm vinto {sqlite3Vacuum(pParse,&X,Y);}
            let db = rhs[1].take_sstr(aux);
            let into = take_opt_boxed_expr(&mut rhs[2]);
            Ok(cmd(SltCmd::Vacuum { db: Some(db), into: into.map(|b| *b) }))
        }
        r::R_vinto_1 => Ok(rhs[1].take()),
        r::R_vinto_2 => Ok(Val::None),
        r::R_cmd_19 => {
            // cmd ::= PRAGMA nm dbnm {sqlite3Pragma(pParse,&X,&Z,0,0);}
            let name = rhs[1].take_sstr(aux);
            let db = opt_sstr(&rhs[2], aux);
            Ok(cmd(SltCmd::Pragma(Box::new(Pragma { db, name, value: None, span: Span::START }))))
        }
        r::R_cmd_20 | r::R_cmd_21 => {
            // PRAGMA nm dbnm (EQ|LP nmnum RP) {sqlite3Pragma(...,&Y,0)}
            let name = rhs[1].take_sstr(aux);
            let db = opt_sstr(&rhs[2], aux);
            let v = val_to_expr(rhs[4].take(), aux);
            Ok(cmd(SltCmd::Pragma(Box::new(Pragma {
                db,
                name,
                value: Some(PragmaValue::Eq(*v)),
                span: Span::START,
            }))))
        }
        r::R_cmd_22 | r::R_cmd_23 => {
            // PRAGMA nm dbnm (EQ|LP minus_num RP) {eDefer=1}
            let name = rhs[1].take_sstr(aux);
            let db = opt_sstr(&rhs[2], aux);
            let v = val_to_expr(rhs[4].take(), aux);
            Ok(cmd(SltCmd::Pragma(Box::new(Pragma {
                db,
                name,
                value: Some(PragmaValue::Eq(*v)),
                span: Span::START,
            }))))
        }
        r::R_plus_num_1 => {
            // plus_num ::= PLUS INTEGER|FLOAT {A = X;}
            Ok(rhs[1].take())
        }
        r::R_plus_num_2 => Ok(rhs[0].take()), // plus_num ::= INTEGER|FLOAT
        r::R_minus_num_1 => {
            // minus_num ::= MINUS INTEGER|FLOAT
            let e = rhs[1].take_expr();
            let span = e.span;
            Ok(Val::Expr(Expr::unary(EOp::Uminus, span, *e)))
        }


        // ---- 触发器 ----
        r::R_trnm_1 => {
            // trnm ::= nm DOT nm（触发器内限定表名 → 上游报错）
            let t = rhs[2].take_tok();
            Err(ParseError::syntax(
                t.span(aux.src),
                "qualified table names are not allowed on INSERT, UPDATE, and DELETE statements within triggers",
            ))
        }
        r::R_cmd_24 => {
            // createkw trigger_decl BEGIN trigger_cmd_list END {sqlite3FinishTrigger(pParse, S, &all);}
            let h = match rhs[1].take() {
                Val::TriggerHead(h) => h,
                other => panic!("trigger_decl 取值错误 {other:?}"),
            };
            let body = match rhs[3].take() {
                Val::TriggerStepList(l) => l,
                other => panic!("trigger_cmd_list 取值错误 {other:?}"),
            };
            Ok(cmd(SltCmd::CreateTrigger(Box::new(CreateTrigger {
                temp: h.temp,
                if_not_exists: h.if_not_exists,
                db: h.db,
                name: h.name,
                before: h.before,
                instead: h.instead,
                delete: h.delete,
                insert: h.insert,
                update_of: h.update_of,
                db_name_of_target: None,
                table: h.table,
                for_each_row: h.for_each_row,
                when: h.when,
                body,
                span: Span::START,
            }))))
        }
        r::R_trigger_decl_1 => {
            // temp TRIGGER ifnotexists nm dbnm trigger_time trigger_event ON fullname foreach_clause when_clause
            let name = rhs[3].take_sstr(aux);
            let db = opt_sstr(&rhs[4], aux);
            let tt = rhs[5].as_int();
            let (before, instead) = match tt {
                0 => (false, false), // AFTER（默认）
                1 => (true, false),  // BEFORE
                _ => (false, true),  // INSTEAD OF
            };
            let ev = rhs[6].take();
            let (delete, insert, update_of) = match ev {
                Val::TriggerEvent(delete, insert, uo) => (delete, insert, uo),
                other => panic!("trigger_event 取值错误 {other:?}"),
            };
            let (db_t, table) = take_fullname(rhs[8].take(), aux);
            let for_each_row = rhs[9].as_int() != 0;
            let when = take_opt_boxed_expr(&mut rhs[10]);
            Ok(Val::TriggerHead(Box::new(TriggerHead {
                temp: rhs[0].as_int() != 0,
                if_not_exists: rhs[2].as_int() != 0,
                name,
                db,
                before,
                instead,
                delete,
                insert,
                update_of,
                table: table.unwrap_or_else(|| SStr::new("", Span::START)),
                db_target: db_t,
                for_each_row,
                when,
            })))
        }
        r::R_trigger_time_1 => {
            // BEFORE|AFTER {A = @X;}
            Ok(Val::Int(if name_of(&rhs[0], aux) == "BEFORE" { 1 } else { 0 }))
        }
        r::R_trigger_time_2 => Ok(Val::Int(2)), // INSTEAD OF {A = TK_INSTEAD;}
        r::R_trigger_time_3 => Ok(Val::Int(0)),
        r::R_trigger_event_1 => {
            // DELETE|INSERT {A.a = @X; A.b = 0;}
            Ok(Val::TriggerEvent(name_of(&rhs[0], aux) == "DELETE", name_of(&rhs[0], aux) == "INSERT", None))
        }
        r::R_trigger_event_2 => Ok(Val::TriggerEvent(false, false, None)), // UPDATE
        r::R_trigger_event_3 => {
            // UPDATE OF idlist {A.a = TK_UPDATE; A.b = X;}
            Ok(Val::TriggerEvent(false, false, Some(rhs[2].take_id_list())))
        }
        r::R_when_clause_1 => Ok(Val::None),
        r::R_when_clause_2 => Ok(rhs[1].take()),
        r::R_trigger_cmd_list_1 => {
            // trigger_cmd_list ::= trigger_cmd_list trigger_cmd SEMI {A->pLast->pNext = X;}
            let mut l = match rhs[0].take() {
                Val::TriggerStepList(l) => l,
                other => panic!("trigger_cmd_list 取值错误 {other:?}"),
            };
            l.push(take_trigger_step(rhs[1].take()));
            Ok(Val::TriggerStepList(l))
        }
        r::R_trigger_cmd_list_2 => {
            let l = vec![take_trigger_step(rhs[0].take())];
            Ok(Val::TriggerStepList(l))
        }
        r::R_tridxby_1 => Err(ParseError::syntax(
            rhs[1].take_sstr(aux).span,
            "the INDEXED BY clause is not allowed on UPDATE or DELETE statements within triggers",
        )),
        r::R_tridxby_2 => Err(ParseError::syntax(
            Span::START,
            "the NOT INDEXED clause is not allowed on UPDATE or DELETE statements within triggers",
        )),
        r::R_trigger_cmd_1 => {
            // UPDATE orconf trnm tridxby SET setlist from where_opt scanpt
            // {sqlite3TriggerUpdateStep(pParse, &X, F, Y, Z, R, B.z, E);}
            let or = int_to_onconf(Some(rhs[1].as_int()));
            let table = rhs[2].take_sstr(aux);
            let sets = rhs[5].take_expr_list();
            let from = rhs[6].take_opt_src_list();
            let w = take_opt_boxed_expr(&mut rhs[7]);
            Ok(Val::TriggerStep(TriggerStep::Update {
                or,
                db: None,
                table,
                sets,
                from,
                where_: w,
            }))
        }
        r::R_trigger_cmd_2 => {
            // scanpt insert_cmd INTO trnm idlist_opt select upsert scanpt
            let ic = rhs[1].as_int();
            let table = rhs[3].take_sstr(aux);
            let cols = rhs[4].take_opt_id_list();
            let sel = rhs[5].take_select();
            let upsert = take_opt_upsert(rhs[6].take());
            Ok(Val::TriggerStep(TriggerStep::Insert {
                or: int_to_onconf(if ic == 0 { None } else { Some(ic) }),
                db: None,
                table,
                columns: cols,
                select: sel,
                upsert,
            }))
        }
        r::R_trigger_cmd_3 => {
            // DELETE FROM trnm tridxby where_opt scanpt
            let table = rhs[2].take_sstr(aux);
            let w = take_opt_boxed_expr(&mut rhs[4]);
            Ok(Val::TriggerStep(TriggerStep::Delete { db: None, table, where_: w }))
        }
        r::R_trigger_cmd_4 => {
            // scanpt select scanpt {sqlite3TriggerSelectStep}
            let sel = rhs[1].take_select();
            Ok(Val::TriggerStep(TriggerStep::Select(sel)))
        }
        r::R_expr_42 => {
            // expr ::= RAISE LP IGNORE RP {TK_RAISE, affExpr = OE_Ignore}
            let mut e = Expr::leaf(EOp::Raise, Span::START);
            e.num = Some(4); // OE_Ignore
            Ok(val_expr(e))
        }
        r::R_expr_43 => {
            // expr ::= RAISE LP raisetype COMMA expr RP {TK_RAISE, affExpr = T, zToken = 消息}
            let kind = rhs[2].as_int();
            let msg = rhs[4].take_expr();
            let mut e = Expr::leaf(EOp::Raise, msg.span);
            e.num = Some(kind);
            e.tok = msg.tok.clone();
            Ok(val_expr(e))
        }
        r::R_raisetype_1 => Ok(Val::Int(1)), // ROLLBACK {OE_Rollback}
        r::R_raisetype_2 => Ok(Val::Int(2)), // ABORT
        r::R_raisetype_3 => Ok(Val::Int(3)), // FAIL
        r::R_cmd_25 => {
            // cmd ::= DROP TRIGGER ifexists fullname {sqlite3DropTrigger}
            let (db, name) = take_fullname(rhs[3].take(), aux);
            Ok(cmd(SltCmd::Drop(Box::new(Drop {
                kind: DropKind::Trigger,
                if_exists: rhs[2].as_int() != 0,
                db,
                name: name.unwrap_or_else(|| SStr::new("", Span::START)),
                span: Span::START,
            }))))
        }
        r::R_cmd_26 => {
            // cmd ::= ATTACH database_kw_opt expr AS expr key_opt {sqlite3Attach(pParse, F, D, K);}
            let f = rhs[2].take_expr();
            let d = rhs[4].take_expr();
            let k = take_opt_boxed_expr(&mut rhs[5]);
            let db = d
                .as_ref()
                .tok
                .clone()
                .unwrap_or_else(|| SStr::new(String::new(), d.span));
            Ok(cmd(SltCmd::Attach { expr: *f, db, key: k.map(|b| *b) }))
        }
        r::R_cmd_27 => {
            // cmd ::= DETACH database_kw_opt expr {sqlite3Detach(pParse, D);}
            let d = rhs[2].take_expr();
            Ok(cmd(SltCmd::Detach { expr: *d }))
        }
        r::R_key_opt_1 => Ok(Val::None),
        r::R_key_opt_2 => Ok(rhs[1].take()),
        r::R_cmd_28 => Ok(cmd(SltCmd::Reindex { db: None, name: None })),
        r::R_cmd_29 => {
            let db = rhs[1].take_sstr(aux);
            let name = opt_sstr(&rhs[2], aux);
            Ok(cmd(SltCmd::Reindex { db: Some(db), name }))
        }
        r::R_cmd_30 => Ok(cmd(SltCmd::Analyze { db: None, name: None })),
        r::R_cmd_31 => {
            let db = rhs[1].take_sstr(aux);
            let name = opt_sstr(&rhs[2], aux);
            Ok(cmd(SltCmd::Analyze { db: Some(db), name }))
        }

        // ---- ALTER TABLE ----
        r::R_cmd_32 => {
            // ALTER TABLE fullname RENAME TO nm {sqlite3AlterRenameTable}
            let (db, name) = take_fullname(rhs[2].take(), aux);
            let new_name = rhs[4].take_sstr(aux);
            Ok(cmd(SltCmd::AlterRenameTable { db, name: name.unwrap_or_else(|| SStr::new("", Span::START)), new_name }))
        }
        r::R_cmd_33 => {
            // ALTER TABLE add_column_fullname ADD kwcolumn_opt columnname carglist
            let (db, name) = take_fullname(rhs[2].take(), aux);
            let mut col = match rhs[4].take() {
                Val::ColumnDef(c) => c,
                other => panic!("columnname 取值错误 {other:?}"),
            };
            if let Val::ConstraintList(cons) = rhs[5].take() {
                col.constraints.extend(cons);
            }
            Ok(cmd(SltCmd::AlterAddColumn {
                db,
                name: name.unwrap_or_else(|| SStr::new("", Span::START)),
                col: Box::new(col),
            }))
        }
        r::R_cmd_34 => {
            // ALTER TABLE fullname DROP kwcolumn_opt nm {sqlite3AlterDropColumn}
            let (db, name) = take_fullname(rhs[2].take(), aux);
            let col = rhs[4].take_sstr(aux);
            Ok(cmd(SltCmd::AlterDropColumn { db, name: name.unwrap_or_else(|| SStr::new("", Span::START)), col }))
        }
        r::R_add_column_fullname_1 => Ok(rhs[0].take()),
        r::R_cmd_35 => {
            // ALTER TABLE fullname RENAME kwcolumn_opt nm TO nm {sqlite3AlterRenameColumn}
            let (db, name) = take_fullname(rhs[2].take(), aux);
            let old = rhs[4].take_sstr(aux);
            let new = rhs[6].take_sstr(aux);
            Ok(cmd(SltCmd::AlterRenameColumn { db, name: name.unwrap_or_else(|| SStr::new("", Span::START)), old, new }))
        }

        // ---- CTE ----
        r::R_with_1 => {
            // with ::= WITH wqlist {sqlite3WithPush}
            Ok(rhs[1].take())
        }
        r::R_with_2 => Ok(rhs[2].take()), // WITH RECURSIVE wqlist
        r::R_wqas_1 => Ok(Val::Int(0)),   // AS {M10d_Any}
        r::R_wqas_2 => Ok(Val::Int(1)),   // AS MATERIALIZED {M10d_Yes}
        r::R_wqas_3 => Ok(Val::Int(2)),   // AS NOT MATERIALIZED {M10d_No}
        r::R_withnm_1 => Ok(rhs[0].take()), // withnm ::= nm {pParse->bHasWith = 1;}（AST 无关）
        r::R_wqitem_1 => {
            // withnm eidlist_opt wqas LP select RP {sqlite3CteNew(pParse,&X,Y,Z,M)}
            let name = rhs[0].take_sstr(aux);
            let cols = rhs[1].take_opt_id_list();
            let m = rhs[2].as_int();
            let sel = rhs[4].take_select();
            Ok(Val::Cte(Cte {
                name,
                columns: cols,
                select: sel,
                materialized: match m {
                    1 => Some(true),
                    2 => Some(false),
                    _ => None,
                },
            }))
        }
        r::R_wqlist_1 => {
            let mut w = With::default();
            w.ctes.push(take_cte(rhs[0].take()));
            Ok(Val::With(Box::new(w)))
        }
        r::R_wqlist_2 => {
            let mut w = *take_with(rhs[0].take());
            w.ctes.push(take_cte(rhs[2].take()));
            Ok(Val::With(Box::new(w)))
        }

        // ---- 窗口 ----
        r::R_windowdefn_list_1 => {
            let mut l = rhs[0].take().take_window_def_list();
            l.push(take_window_def(rhs[2].take(), aux));
            Ok(Val::WindowDefList(l))
        }
        r::R_windowdefn_list_2 => {
            let l = vec![take_window_def(rhs[0].take(), aux)];
            Ok(Val::WindowDefList(l))
        }
        r::R_windowdefn_1 => {
            // nm AS LP window RP {Y->zName = X; A = Y;}
            let mut w = take_window(rhs[3].take(), aux);
            w.defined_as = Some(rhs[0].take_sstr(aux));
            Ok(Val::WindowDef(Box::new(w)))
        }
        r::R_window_1 => {
            // PARTITION BY nexprlist orderby_opt frame_opt {WindowAssemble(Z, X, Y, 0)}
            let mut w = take_window(rhs[4].take(), aux);
            w.partition = Some(rhs[2].take_expr_list());
            w.order_by = take_opt_expr_list(&mut rhs[3]);
            Ok(Val::Window(Box::new(w)))
        }
        r::R_window_2 => {
            // nm PARTITION BY nexprlist orderby_opt frame_opt {WindowAssemble(Z, X, Y, &W)}
            let mut w = take_window(rhs[5].take(), aux);
            w.name = Some(rhs[0].take_sstr(aux));
            w.partition = Some(rhs[3].take_expr_list());
            w.order_by = take_opt_expr_list(&mut rhs[4]);
            Ok(Val::Window(Box::new(w)))
        }
        r::R_window_3 => {
            // ORDER BY sortlist frame_opt
            let mut w = take_window(rhs[3].take(), aux);
            w.order_by = Some(rhs[2].take_expr_list());
            Ok(Val::Window(Box::new(w)))
        }
        r::R_window_4 => {
            // nm ORDER BY sortlist frame_opt
            let mut w = take_window(rhs[4].take(), aux);
            w.name = Some(rhs[0].take_sstr(aux));
            w.order_by = Some(rhs[3].take_expr_list());
            Ok(Val::Window(Box::new(w)))
        }
        r::R_window_5 => {
            // nm frame_opt {sqlite3WindowAssemble(pParse, Z, 0, 0, &W);}
            let mut w = take_window(rhs[1].take(), aux);
            w.name = Some(rhs[0].take_sstr(aux));
            Ok(Val::Window(Box::new(w)))
        }
        r::R_frame_opt_1 => {
            // frame_opt ::= . {WindowAlloc(0, TK_UNBOUNDED, 0, TK_CURRENT, 0, 0)}
            Ok(Val::Window(Box::new(WindowDef {
                span: aux.look.span(aux.src),
                name: None,
                defined_as: None,
                partition: None,
                order_by: None,
                frame: Some(Frame {
                    mode: FrameMode::Range,
                    start: FrameBound { kind: BoundKind::UnboundedPreceding, expr: None },
                    end: Some(FrameBound { kind: BoundKind::CurrentRow, expr: None }),
                    exclude: None,
                }),
            })))
        }
        r::R_frame_opt_2 => {
            // range_or_rows frame_bound_s frame_exclude_opt {WindowAlloc(X, Y.eType, Y.pExpr, TK_CURRENT, 0, Z)}
            let mode = int_to_frame_mode(rhs[0].as_int());
            let start = take_frame_bound(rhs[1].take());
            let exclude = take_exclude(rhs[2].take());
            Ok(Val::Window(Box::new(WindowDef {
                span: aux.look.span(aux.src),
                name: None,
                defined_as: None,
                partition: None,
                order_by: None,
                frame: Some(Frame { mode, start, end: Some(FrameBound { kind: BoundKind::CurrentRow, expr: None }), exclude }),
            })))
        }
        r::R_frame_opt_3 => {
            // … BETWEEN frame_bound_s AND frame_bound_e frame_exclude_opt
            let mode = int_to_frame_mode(rhs[0].as_int());
            let start = take_frame_bound(rhs[2].take());
            let end = take_frame_bound(rhs[4].take());
            let exclude = take_exclude(rhs[5].take());
            Ok(Val::Window(Box::new(WindowDef {
                span: aux.look.span(aux.src),
                name: None,
                defined_as: None,
                partition: None,
                order_by: None,
                frame: Some(Frame { mode, start, end: Some(end), exclude }),
            })))
        }
        r::R_range_or_rows_1 => {
            // RANGE|ROWS|GROUPS {A = @X;}
            Ok(Val::Int(match name_of(&rhs[0], aux) {
                "ROWS" => 1,
                "GROUPS" => 2,
                _ => 0,
            }))
        }
        r::R_frame_bound_s_1 => Ok(rhs[0].take()),
        r::R_frame_bound_s_2 => Ok(Val::FrameBound(FrameBound { kind: BoundKind::UnboundedPreceding, expr: None })),
        r::R_frame_bound_e_1 => Ok(rhs[0].take()),
        r::R_frame_bound_e_2 => Ok(Val::FrameBound(FrameBound { kind: BoundKind::UnboundedFollowing, expr: None })),
        r::R_frame_bound_1 => {
            // expr PRECEDING|FOLLOWING {A.eType = @Y; A.pExpr = X;}
            let e = rhs[0].take_expr();
            let kind = if name_of(&rhs[1], aux) == "PRECEDING" {
                BoundKind::Preceding
            } else {
                BoundKind::Following
            };
            Ok(Val::FrameBound(FrameBound { kind, expr: Some(*e) }))
        }
        r::R_frame_bound_2 => Ok(Val::FrameBound(FrameBound { kind: BoundKind::CurrentRow, expr: None })),
        r::R_frame_exclude_opt_1 => Ok(Val::None),
        r::R_frame_exclude_opt_2 => Ok(rhs[1].take()),
        r::R_frame_exclude_1 => Ok(Val::Int(1)), // NO OTHERS
        r::R_frame_exclude_2 => Ok(Val::Int(2)), // CURRENT ROW
        r::R_frame_exclude_3 => {
            // GROUP|TIES {A = @X;}
            Ok(Val::Int(if name_of(&rhs[0], aux) == "GROUP" { 3 } else { 4 }))
        }
        r::R_window_clause_1 => Ok(rhs[1].take()),
        r::R_filter_over_1 | r::R_filter_over_2 | r::R_filter_over_3 => {
            // filter_clause 与 over_clause 都以 FilterOver 信封返回：
            //   filter_clause => FilterOver(Some(filter), None)
            //   over_clause   => FilterOver(None, Some(over))
            // 旧实现把信封当裸 Expr 传给 take_opt_boxed_expr → panic；
            // 这里先拆信封，再按规则号补第二个分量。
            let (filter, mut over) = match rhs[0].take() {
                Val::FilterOver(filter, over) => (filter, over),
                Val::None => (None, None),
                other => panic!("filter_over 取值错误 {other:?}"),
            };
            if rule == r::R_filter_over_1 {
                over = take_opt_window(rhs[1].take());
            }
            Ok(Val::FilterOver(filter, over))
        }
        r::R_over_clause_1 => {
            let w = take_window(rhs[2].take(), aux);
            Ok(Val::FilterOver(None, Some(Box::new(w))))
        }
        r::R_over_clause_2 => {
            let n = rhs[1].take_sstr(aux);
            Ok(Val::FilterOver(
                None,
                Some(Box::new(WindowDef {
                    span: n.span,
                    name: Some(n),
                    defined_as: None,
                    partition: None,
                    order_by: None,
                    frame: None,
                })),
            ))
        }
        r::R_filter_clause_1 => {
            let e = rhs[3].take_expr();
            Ok(Val::FilterOver(Some(e), None))
        }
        r::R_term_5 => {
            // term ::= QNUMBER {tokenExpr(@X) + sqlite3DequoteNumber}
            let t = rhs[0].take_tok();
            let raw = t.dequote(aux.src).replace('_', "");
            let op = if raw.contains('.') || raw.contains('e') || raw.contains('E') {
                EOp::Float
            } else {
                EOp::Integer
            };
            let span = t.span(aux.src);
            Ok(val_expr(Expr::leaf(op, span).with_tok(SStr::new(raw, span))))
        }

        // ---- 建树所需的显式无动作规则（lemon 默认值语义不适用于 AST 构建）----
        r::R_columnlist_1 | r::R_columnlist_2 => {
            let (base, prev) = if rule == r::R_columnlist_1 { (2usize, true) } else { (0usize, false) };
            let mut elems = if prev {
                match rhs[0].take() {
                    Val::TableElemList(l) => l,
                    other => panic!("columnlist 取值错误 {other:?}"),
                }
            } else {
                Vec::new()
            };
            let mut col = match rhs[base].take() {
                Val::ColumnDef(c) => c,
                other => panic!("columnname 取值错误 {other:?}"),
            };
            if let Val::ConstraintList(cons) = rhs[base + 1].take() {
                col.constraints.extend(cons);
            }
            elems.push(TableElem::Column(col));
            Ok(Val::TableElemList(elems))
        }
        r::R_carglist_1 => {
            // carglist ::= carglist ccons
            let mut l = match rhs[0].take() {
                Val::ConstraintList(l) => l,
                Val::None => Vec::new(),
                other => panic!("carglist 取值错误 {other:?}"),
            };
            if let Val::ColumnConstraint(c) = rhs[1].take() {
                l.push(c);
            }
            Ok(Val::ConstraintList(l))
        }
        r::R_carglist_2 => Ok(Val::ConstraintList(Vec::new())),
        r::R_conslist_1 | r::R_conslist_2 => {
            let (base, prev) = if rule == r::R_conslist_1 { (2usize, true) } else { (0usize, false) };
            let mut l = if prev {
                match rhs[0].take() {
                    Val::TableConstraintList(l) => l,
                    Val::TableConstraint(c) => vec![c],
                    other => panic!("conslist 取值错误 {other:?}"),
                }
            } else {
                Vec::new()
            };
            if let Val::TableConstraint(c) = rhs[base].take() {
                l.push(c);
            }
            Ok(Val::TableConstraintList(l))
        }
        r::R_conslist_opt_2 => {
            // conslist_opt ::= COMMA conslist（conslist ::= tcons 为被 lemon 消除的
            // 无动作单元规则，值直达为单个 TableConstraint——在此归一为列表）
            match rhs[1].take() {
                Val::TableConstraintList(l) => Ok(Val::TableConstraintList(l)),
                Val::TableConstraint(c) => Ok(Val::TableConstraintList(vec![c])),
                Val::None => Ok(Val::None),
                other => panic!("conslist 取值错误 {other:?}"),
            }
        }

        // ---- 表值函数模块（vtab）——显式 Unsupported（带产生式名，入缺口清单）----
        r::R_cmd_36 | r::R_cmd_37 | r::R_create_vtab_1 | r::R_vtabarg_1 | r::R_vtabarg_2
        | r::R_vtabargtoken_1 | r::R_vtabargtoken_2 | r::R_lp_1 | r::R_vtabarglist_1
        | r::R_vtabarglist_2 | r::R_anylist_1 | r::R_anylist_2 | r::R_anylist_3 => {
            unsupported(rule, rhs, aux)
        }

        // 默认臂：无动作规则（lemon 语义：LHS 值 = $1；空右部 → 无值）
        _ => {
            if r::RULE_C_ACTION[rule as usize].is_empty() {
                if rhs.is_empty() {
                    Ok(Val::None)
                } else {
                    Ok(rhs[0].take())
                }
            } else {
                unsupported(rule, rhs, aux)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 辅助件（动作公用）
// ---------------------------------------------------------------------------

use crate::span::Pos;

fn cmd(c: SltCmd) -> Val {
    Val::Cmd(Box::new(c))
}

/// likeop 的操作符原文：在右部里找对应 token 的原文；找不到用符号名。
#[allow(dead_code)]
fn op_text(rhs: &[Val], aux: &Aux, sym: i32) -> &'static str {
    for v in rhs {
        if let Val::Tok(t2) = v {
            if t2.sym == sym {
                let leaked: &'static str = Box::leak(t2.text(aux.src).to_string().into_boxed_str());
                return leaked;
            }
        }
    }
    Box::leak(t::YY_TOKEN_NAME[sym as usize].to_string().into_boxed_str())
}

fn val_expr(e: Expr) -> Val {
    Val::Expr(Box::new(e))
}

/// nmnum 的取值（plus_num=Expr / nm|ON|DELETE|DEFAULT=Token）→ Expr。
fn val_to_expr(v: Val, aux: &Aux) -> Box<Expr> {
    match v {
        Val::Expr(e) => e,
        Val::Tok(t) => {
            let span = t.span(aux.src);
            Box::new(Expr::leaf(EOp::Id, span).with_tok(sstr_of(&t, aux)))
        }
        other => panic!("pragma 值取值错误 {other:?}"),
    }
}

#[allow(dead_code)]
fn take_batch(v: Val) -> Batch {
    match v {
        Val::Batch(b) => b,
        other => panic!("cmdlist 取值错误 {other:?}"),
    }
}

fn take_cmd(v: Val, _aux: &Aux) -> Result<SltCmd, ParseError> {
    match v {
        Val::Cmd(c) => Ok(*c),
        Val::Select(s) => Ok(SltCmd::Select(s)),
        Val::None => Ok(SltCmd::Nop),
        other => Err(ParseError::unsupported(
            Span::START,
            format!("未知 cmd 值形态 {other:?}"),
        )),
    }
}

fn take_cmd_opt(v: Val, aux: &Aux) -> Result<SltCmd, ParseError> {
    match v {
        Val::None => Ok(SltCmd::Nop),
        other => take_cmd(other, aux),
    }
}

fn take_create_table(v: Val, _aux: &Aux) -> Result<CreateTable, ParseError> {
    match v {
        Val::Cmd(c) => match *c {
            SltCmd::CreateTable(t) => Ok(*t),
            other => panic!("create_table 取值错误 {other:?}"),
        },
        other => panic!("create_table 取值错误 {other:?}"),
    }
}

fn apply_create_table_args(
    c: &mut CreateTable,
    v: Val,
    aux: &mut Aux,
) -> Result<(), ParseError> {
    if let Val::CreateTableAs(sel, cols, cons, bits) = v {
        c.select = Some(sel);
        if let Some(elems) = cols {
            c.body.extend(elems);
        }
        if let Some(cl) = cons {
            for tc in cl {
                c.body.push(TableElem::Constraint(tc));
            }
        }
        if let Some(b) = bits {
            c.without_rowid = b & 1 != 0;
            c.strict = b & 2 != 0;
        }
        return Ok(());
    }
    if let Val::CreateArgs(cols, cons, bits) = v {
        if let Some(elems) = cols {
            c.body.extend(elems);
        }
        if let Some(cl) = cons {
            for tc in cl {
                c.body.push(TableElem::Constraint(tc));
            }
        }
        if let Some(b) = bits {
            c.without_rowid = b & 1 != 0;
            c.strict = b & 2 != 0;
        }
        if let Some(d) = aux.pending_fk_defer.take() {
            attach_defer(c, int_to_fkdefer(d));
        }
        return Ok(());
    }
    match v {
        Val::Int(bits) => {
            // table_option_set（WITHOUT ROWID=1 / STRICT=2）
            c.without_rowid = bits & 1 != 0;
            c.strict = bits & 2 != 0;
            Ok(())
        }
        Val::Select(s) => {
            c.select = Some(s);
            Ok(())
        }
        Val::TableElemList(elems) => {
            c.body = elems;
            // 挂起的外键 deferral：附着到最后一个 REFERENCES 约束
            if let Some(d) = aux.pending_fk_defer.take() {
                attach_defer(c, int_to_fkdefer(d));
            }
            Ok(())
        }
        Val::None => Ok(()),
        other => panic!("create_table_args 取值错误 {other:?}"),
    }
}

fn attach_defer(c: &mut CreateTable, d: FkDefer) {
    for e in c.body.iter_mut().rev() {
        if let TableElem::Column(col) = e {
            if let Some(last) = col.constraints.iter_mut().rev().find(|x| matches!(x.kind, ColumnConstraintKind::References(_))) {
                if let ColumnConstraintKind::References(fk) = &mut last.kind {
                    fk.defer = Some(d);
                    return;
                }
            }
        }
        if let TableElem::Constraint(TableConstraint::ForeignKey { fk, .. }) = e {
            fk.defer = Some(d);
            return;
        }
    }
}

fn constraint(
    kind: ColumnConstraintKind,
    on_conflict: Option<i64>,
    span: Span,
    aux: &mut Aux,
) -> Val {
    let name = aux.pending_constraint_name.take();
    aux.pending_constraint_name = None;
    Val::ColumnConstraint(ColumnConstraint { kind, on_conflict: int_to_onconf(on_conflict), span, name })
}

fn take_opt_type(v: Val, _aux: &Aux) -> Option<TypeName> {
    match v {
        Val::None => None,
        Val::TypeName(mut t) => {
            t.n = None;
            t.m = None;
            Some(t)
        }
        other => panic!("typetoken 取值错误 {other:?}"),
    }
}

fn take_type_name(v: Val, aux: &Aux) -> Option<TypeName> {
    take_opt_type(v, aux)
}

fn opt_sstr(v: &Val, aux: &Aux) -> Option<SStr> {
    match v {
        Val::None => None,
        Val::Tok(t) => Some(sstr_of(t, aux)),
        Val::SStr(s) => Some(s.clone()),
        other => panic!("nm 取值错误 {other:?}"),
    }
}

fn int_to_txkind(v: i64) -> Option<TxKind> {
    match v {
        1 => Some(TxKind::Deferred),
        2 => Some(TxKind::Immediate),
        3 => Some(TxKind::Exclusive),
        _ => None,
    }
}

fn int_to_onconf(v: Option<i64>) -> Option<OnConflictAction> {
    use OnConflictAction::*;
    Some(match v? {
        1 => Rollback,
        2 => Abort,
        3 => Fail,
        4 => Ignore,
        5 => Replace,
        _ => return None,
    })
}

fn int_to_sortdir(v: i64) -> Option<SortDir> {
    match v {
        0 => Some(SortDir::Asc),
        1 => Some(SortDir::Desc),
        _ => None,
    }
}

fn int_to_fkdefer(v: i64) -> FkDefer {
    match v {
        1 => FkDefer::InitiallyDeferred,
        2 => FkDefer::InitiallyImmediate,
        _ => FkDefer::NotDeferred,
    }
}

/// refargs 打包值 → 动作列表（与上游 OE 打包位一致：insert 低字节、delete 中、update 高）。
fn decode_fk_actions(packed: i64) -> Vec<FkAction> {
    let mut out = Vec::new();
    let upd = (packed >> 16) & 0xff;
    let del = (packed >> 8) & 0xff;
    let ins = packed & 0xff;
    let act = |v: i64| -> Option<FkAct> {
        Some(match v {
            1 => FkAct::SetNull,
            2 => FkAct::SetDefault,
            3 => FkAct::Cascade,
            4 => FkAct::Restrict,
            _ => return None,
        })
    };
    if del > 0 {
        if let Some(a) = act(del) {
            out.push(FkAction::OnDelete(a));
        }
    }
    if ins > 0 {
        if let Some(a) = act(ins) {
            out.push(FkAction::OnInsert(a));
        }
    }
    if upd > 0 {
        if let Some(a) = act(upd) {
            out.push(FkAction::OnUpdate(a));
        }
    }
    out
}

fn unsupported(rule: i32, rhs: &[Val], aux: &Aux) -> Result<Val, ParseError> {
    // span：取右部 token 的覆盖区间；没有 token 时锚在 lookahead
    let mut span = aux.look.span(aux.src);
    for v in rhs {
        collect_val_span(v, aux, &mut span);
    }
    Err(ParseError::unsupported(span, r::RULE_TEXT[rule as usize].to_string()))
}

fn collect_val_span(v: &Val, aux: &Aux, span: &mut Span) {
    let merge = |s: Span, acc: &mut Span| {
        let merged = Span::merge(*acc, s);
        *acc = merged;
    };
    match v {
        Val::Tok(t) => merge(t.span(aux.src), span),
        Val::Pos(p) => merge(Span::from_offsets(aux.src, *p as usize, *p as usize), span),
        Val::Expr(e) => merge(e.span, span),
        Val::ExprList(l) => {
            for it in &l.items {
                merge(it.expr.span, span);
            }
        }
        Val::Cmd(_) | Val::Select(_) | Val::Batch(_) => {}
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 取值与映射辅助（动作公用；类型错配 panic = 翻译缺陷，响亮暴露）
// ---------------------------------------------------------------------------

fn take_opt_boxed_expr(v: &mut Val) -> Option<Box<Expr>> {
    match v.take() {
        Val::None => None,
        Val::Expr(e) => Some(e),
        other => panic!("where/having 取值错误 {other:?}"),
    }
}

fn take_opt_expr_list(v: &mut Val) -> Option<ExprList> {
    match v.take() {
        Val::None => None,
        Val::ExprList(l) => Some(l),
        other => panic!("exprlist 取值错误 {other:?}"),
    }
}

fn name_of(v: &Val, _aux: &Aux) -> &'static str {
    match v {
        Val::Tok(t) => super::tables_gen::YY_TOKEN_NAME
            .get(t.sym as usize)
            .copied()
            .unwrap_or("?"),
        Val::SStr(s) => Box::leak(s.text.clone().into_boxed_str()),
        other => panic!("期望 token，得到 {other:?}"),
    }
}

#[allow(dead_code)]
fn name_of_at(rhs: &[Val], aux: &Aux, i: usize) -> &'static str {
    rhs.get(i).map(|v| name_of(v, aux)).unwrap_or("")
}

fn binop_of(v: &Val, aux: &Aux) -> EOp {
    use EOp::*;
    match name_of(v, aux) {
        "LT" => Lt,
        "GT" => Gt,
        "GE" => Ge,
        "LE" => Le,
        "EQ" => Eq,
        "NE" => Ne,
        "BITAND" => Bitand,
        "BITOR" => Bitor,
        "LSHIFT" => Lshift,
        "RSHIFT" => Rshift,
        "PLUS" => Plus,
        "MINUS" => Minus,
        "STAR" => Star,
        "SLASH" => Slash,
        "REM" => Rem,
        "CONCAT" => Concat,
        other => panic!("未知二元算符 {other}"),
    }
}

fn take_pos(v: &Val) -> u32 {
    match v {
        Val::Pos(p) => *p,
        other => panic!("scanpt 取值错误 {other:?}"),
    }
}

fn take_opt_tok(v: &mut Val, _aux: &Aux) -> Option<Token> {
    match v.take() {
        Val::None => None,
        Val::Tok(t) => Some(t),
        other => panic!("nm/dbnm 取值错误 {other:?}"),
    }
}

fn star_span(v: &Val, aux: &Aux) -> Span {
    match v {
        Val::Pos(p) => Span::from_offsets(aux.src, *p as usize, *p as usize),
        Val::Tok(t) => t.span(aux.src),
        other => panic!("scanpt STAR 取值错误 {other:?}"),
    }
}

/// nm + dbnm → (db, table)。
fn split_dbnm(nm: Option<Token>, dbnm: Option<Token>, aux: &Aux) -> (Option<SStr>, Option<SStr>) {
    let table = nm.map(|t| sstr_of(&t, aux));
    let db = dbnm.map(|t| sstr_of(&t, aux));
    (db, table)
}

/// fullname SrcList → (db, 表名)。
fn take_fullname(v: Val, _aux: &Aux) -> (Option<SStr>, Option<SStr>) {
    match v {
        Val::SrcList(s) => {
            let it = s.items.into_iter().next().unwrap_or_default();
            (it.db, it.table)
        }
        other => panic!("fullname 取值错误 {other:?}"),
    }
}

fn take_on_using(v: Val) -> (Option<Box<Expr>>, Option<IdList>) {
    match v {
        Val::OnUsing(o, u) => (o, u),
        Val::None => (None, None),
        other => panic!("on_using 取值错误 {other:?}"),
    }
}

fn take_limit(v: Val) -> (Option<Box<Expr>>, Option<Box<Expr>>) {
    match v {
        Val::LimitPair(l, o) => (l, o),
        Val::None => (None, None),
        other => panic!("limit_opt 取值错误 {other:?}"),
    }
}

fn take_with(v: Val) -> Box<With> {
    match v {
        Val::With(w) => w,
        Val::None => Box::new(With::default()),
        other => panic!("with 取值错误 {other:?}"),
    }
}

fn take_cte(v: Val) -> Cte {
    match v {
        Val::Cte(c) => c,
        other => panic!("wqitem 取值错误 {other:?}"),
    }
}

fn take_window(v: Val, aux: &Aux) -> WindowDef {
    match v {
        Val::Window(w) => *w,
        Val::None => WindowDef {
            span: aux.look.span(aux.src),
            name: None,
            defined_as: None,
            partition: None,
            order_by: None,
            frame: Some(Frame {
                mode: FrameMode::Range,
                start: FrameBound { kind: BoundKind::UnboundedPreceding, expr: None },
                end: Some(FrameBound { kind: BoundKind::CurrentRow, expr: None }),
                exclude: None,
            }),
        },
        other => panic!("window 取值错误 {other:?}"),
    }
}

fn take_opt_window(v: Val) -> Option<Box<WindowDef>> {
    match v {
        Val::None => None,
        Val::Window(w) => Some(w),
        Val::FilterOver(_, w) => w,
        other => panic!("over_clause 取值错误 {other:?}"),
    }
}

fn take_window_defs(v: Val, _aux: &Aux) -> Vec<WindowDef> {
    match v {
        Val::None => Vec::new(),
        Val::WindowDefList(l) => l,
        Val::Window(w) => vec![*w],
        other => panic!("window_clause 取值错误 {other:?}"),
    }
}

fn take_frame_bound(v: Val) -> FrameBound {
    match v {
        Val::FrameBound(b) => b,
        other => panic!("frame_bound 取值错误 {other:?}"),
    }
}

fn take_exclude(v: Val) -> Option<Exclude> {
    match v {
        Val::None => None,
        Val::Int(i) => Some(match i {
            1 => Exclude::NoOthers,
            2 => Exclude::CurrentRow,
            3 => Exclude::Group,
            _ => Exclude::Ties,
        }),
        other => panic!("frame_exclude 取值错误 {other:?}"),
    }
}

fn int_to_frame_mode(v: i64) -> FrameMode {
    match v {
        1 => FrameMode::Rows,
        2 => FrameMode::Groups,
        _ => FrameMode::Range,
    }
}

fn int_to_nulls(v: i64) -> Option<NullsSort> {
    match v {
        0 => Some(NullsSort::First),
        1 => Some(NullsSort::Last),
        _ => None,
    }
}

fn int_to_compound(v: i64) -> CompoundOp {
    match v {
        1 => CompoundOp::Union,
        2 => CompoundOp::UnionAll,
        3 => CompoundOp::Except,
        _ => CompoundOp::Intersect,
    }
}

fn apply_distinct(sel: &mut Select, v: i64) {
    sel.distinct = match v {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    };
}

fn take_trigger_step(v: Val) -> TriggerStep {
    match v {
        Val::TriggerStep(s) => s,
        Val::Select(s) => TriggerStep::Select(s),
        other => panic!("trigger_cmd 取值错误 {other:?}"),
    }
}

#[allow(dead_code)]
fn take_window_def(v: Val, aux: &Aux) -> WindowDef {
    take_window(v, aux)
}

#[allow(dead_code)]
fn take_window_def_list(v: Val) -> Vec<WindowDef> {
    match v {
        Val::WindowDefList(l) => l,
        other => panic!("windowdefn_list 取值错误 {other:?}"),
    }
}

fn take_opt_upsert(v: Val) -> Option<Box<Upsert>> {
    match v {
        Val::None => None,
        Val::Upsert(u) => Some(u),
        Val::Select(_) | Val::Expr(_) => None,
        other => panic!("upsert 取值错误 {other:?}"),
    }
}

/// IN 家族的形状决定（上游 action 的确定性分支；常量判定为保守近似，
/// 见 docs/DEVIATIONS.md D-5）。
fn build_in(l: Expr, list: ExprList, aux: &Aux) -> Result<Box<Expr>, ParseError> {
    if list.items.is_empty() {
        // IN () → true/false 字面量（有函数时退化为 OR/AND 连接）
        let has_func = expr_has_function(&l);
        let tf = Expr::leaf(EOp::TrueFalse, aux.look.span(aux.src))
            .with_tok(SStr::new("true", aux.look.span(aux.src)));
        if has_func {
            let span = Span::merge(l.span, tf.span);
            return Ok(Box::new(Expr::binary(EOp::Or, span, tf, l)));
        }
        return Ok(Box::new(tf));
    }
    if list.items.len() == 1 && l.op != EOp::Vector && is_constant(&list.items[0].expr) {
        // 单常量 → TK_EQ(UPLUS(rhs))
        let rhs = list.items.into_iter().next().unwrap().expr;
        let span = Span::merge(l.span, rhs.span);
        let up = Expr::unary(EOp::Uplus, rhs.span, rhs);
        return Ok(Box::new(Expr::binary(EOp::Eq, span, l, *up)));
    }
    let span = l.span;
    let mut e = Expr::leaf(EOp::In, span);
    e.left = Some(Box::new(l));
    e.args = Some(list);
    Ok(Box::new(e))
}

/// 常量保守判定：不含列引用/变量/子查询/窗口/函数调用。
fn is_constant(e: &Expr) -> bool {
    if matches!(
        e.op,
        EOp::Id
            | EOp::Column
            | EOp::Variable
            | EOp::Select
            | EOp::Exists
            | EOp::Function
    ) {
        return false;
    }
    if let Some(s) = &e.select {
        return is_constant_select(s);
    }
    e.left.as_ref().map(|x| is_constant(x)).unwrap_or(true)
        && e.right.as_ref().map(|x| is_constant(x)).unwrap_or(true)
        && e.args.as_ref().map(|l| l.items.iter().all(|i| is_constant(&i.expr))).unwrap_or(true)
}

fn is_constant_select(s: &Select) -> bool {
    s.from.is_none()
        && s.where_.is_none()
        && s.prior.is_none()
        && s.cols.items.iter().all(|i| is_constant(&i.expr))
}

fn expr_has_function(e: &Expr) -> bool {
    if e.op == EOp::Function {
        return true;
    }
    e.left.as_ref().map(|x| expr_has_function(x)).unwrap_or(false)
        || e.right.as_ref().map(|x| expr_has_function(x)).unwrap_or(false)
        || e.args.as_ref().map(|l| l.items.iter().any(|i| expr_has_function(&i.expr))).unwrap_or(false)
}
