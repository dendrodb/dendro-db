# dendro-parse 进度账本

> 保证中断可续：每阶段完成必须更新本文件并提交。
> 机制（2026-11-26 修订定案）：goyacc / libpg_query 式一步直译——上游 .y/.l 直接翻译为
> Rust（表数据 + 栈机器 + 动作分派 + 上游节点镜像 AST），不走中间通用语法树态。
> （已否决：剥 C 动作出通用产生式树、语义事后 lowering 的中间态方案。）

## 上游语法文件获取（只抓需要的文件）

版本锁定与文件清单在 `grammar/upstreams.tsv`；详细困难/升级流程见
[UPSTREAM-GRAMMAR.md](UPSTREAM-GRAMMAR.md)。

```bash
# 校验本地与锁定 tag（SQLite 3.50.4 / PG REL_16_16）
crates/dendro-parse/scripts/fetch-grammar.sh --check sqlite pg
# 抓取/更新（默认 core；AST 阶段用 --stage ast）
crates/dendro-parse/scripts/fetch-grammar.sh pg
crates/dendro-parse/scripts/fetch-grammar.sh --stage ast pg
```

## 再生成命令（regen）

```bash
# SQLite（需 cc；用 grammar/sqlite/lemon.c 编译上游 lemon 本体跑表）
cargo run -p dendro-parse --bin regen -- sqlite
# 中间产物在 /tmp/dendro-parse-regen/sqlite/；入库的只有最终 Rust 数据表。
```

## 阶段状态

| 阶段 | 状态 | 说明 |
|---|---|---|
| P0 SQLite 全链路 | ✅ 完成（2026-11-26） | parse.y@3.50.4 + tokenize.c 直译；验收全绿 |
| P1 PG | 🚧 奠基已提交 | grammar/pg/ 三件套入库（现锁定 REL_16_16）；bison 3.8.2 直通 gram.y 验证：519 终端 / 3285 规则 / 6223 状态 / 0 冲突，yytname/yydefact/yydefgoto/yypact/yypgoto/yytable/yycheck/yyr1/yyr2 全套可提取 |
| P2 MySQL | ⬜ 未开始 | sql_yacc.yy @ mysql-8.0.46 走 bison 提取（`%expect 63`，非 0 冲突）；按可解析语句覆盖率列已支持/未支持清单 |

## P0（SQLite 3.50.4）——已完成

| 步骤 | 状态 | 说明 |
|---|---|---|
| 上游语料入库 | ✅ | parse.y / tokenize.c / mkkeywordhash.c / lemon.c / lempar.c @ version-3.50.4 |
| regen：上游 lemon 本体产表 + 机械提取 | ✅ | 表与 parse.c 逐值同构（见 DEVIATIONS D-1 的 bison→lemon 转向记录） |
| 词法器移植（tokenize.c） | ✅ | 含 WINDOW/OVER/FILTER 上下文分析、QNUMBER（`_` 分隔符）、EOF 注入协议；12 项单测 |
| LALR 运行时（lempar.c 移植） | ✅ | 查表/SHIFTREDUCE/fallback/wildcard/错误位置逐行对齐；步数护栏 |
| sltAST + 动作直译 | ✅ | 409 规则：支持面直译；vtab 族显式 Unsupported；`{NEVER-REDUCE}`/单元规则消除语义对齐 |
| 验收测试 | ✅ | 见下「验收基线」 |

### 验收基线（2026-11-26，全绿）

- **slt 语料**：`tests/slt/dendro/*.slt` 全部 274 条 statement 与 python sqlite3(3.46.1)
  oracle 分类基线**零错位**——231 条 SQLite 语法全部解析成功，43 条 dendro 扩展语法
  （BRANCH/USE/CHECKPOINT/MERGE/GRANT/REVOKE/DECLARE/CLOSE/CREATE OR REPLACE VIEW/
  FOR SYSTEM_TIME）全部响亮拒绝（带位置）。
- **缺口形态 golden**（tests/gaps_golden.rs + tests/corpus/gaps/*.txt）：
  GLOB ✓、PRAGMA table_info(t) ✓、PRAGMA journal_mode=WAL ✓、INDEXED BY ✓、
  NOT INDEXED ✓、窗口 frame EXCLUDE ✓、upsert（target+where+do-update+where）✓、
  RETURNING ✓。**7 个 sqlparser 缺口中 SQLite 侧全部覆盖**；
  SHOW VARIABLES LIKE 与 SET @a:=1 属 MySQL 语法，随 P2 验收。
- **round-trip 不动点**：30 个代表性形状（SELECT/DML/表达式族）AST→文本→再解析
  紧凑渲染同构（tests/roundtrip.rs）。
- **错误位置**：SELEC 1（near "SELEC"）、跨行偏移、非法 token（!）、incomplete input、
  Unsupported 带产生式名（tests/error_spans.rs）。
- 测试合计 21 个用例 0 失败，编译零警告。

### 已支持面（P0）

SELECT 族（复合/CTE/joins/子查询/窗口含 EXCLUDE/FILTER/DISTINCT/VALUES/ORDER/LIMIT）；
表达式全集（算术/比较/逻辑/LIKE 家族/BETWEEN/IN/CASE/CAST/COLLATE/EXISTS/RAISE/
变量/blob/qnumber/CTIME/向量/函数含 DISTINCT+FILTER+OVER）；INSERT（含 upsert 全形/
RETURNING）；UPDATE/DELETE（含 orconf/INDEXED BY/FROM/RETURNING）；CREATE TABLE（列
约束族/生成列/表约束/WITHOUT ROWID/STRICT/AS SELECT）；CREATE INDEX/VIEW/TRIGGER；
DROP 族；PRAGMA；事务/SAVEPOINT；ATTACH/DETACH/VACUUM/ANALYZE/REINDEX；ALTER 族；
EXPLAIN。

### 未支持清单（P0，显式 Unsupported）

- 虚拟表族：`create_vtab ::= …`、`vtabarg*`、`anylist`（13 条规则）——
  `CREATE VIRTUAL TABLE … USING …` 返回 Unsupported（带产生式名）。
- 注意：SQLITE_ENABLE_ORDERED_SET_AGGREGATES（WITHIN GROUP）按默认 build 未编译进语法。

## 机制修订记录

- 2026-11-26 初版：剥 C 动作出通用产生式树、事后 lowering（已否决）。
- 2026-11-26 修订：goyacc 式直译（表数据 + 栈机器 + 动作分派 + 上游节点镜像 AST）。
- 2026-11-26 表源定案：SQLite 的 LALR 表**由上游 lemon 本体生成**（bison 的 LALR
  合并与 r/r 裁决与 lemon 不同，微型歧义语法 16 状态/3 冲突 vs 10 状态/0 冲突，
  且 BETWEEN/AND 家族会裁出与 SQLite 语义相反的树）；PG/MySQL 上游本就用 bison，
  走 bison 表提取。详见 DEVIATIONS D-1。

## P1 入口（续作指引）

1. ✅ 已完成：grammar/pg/ 三件套入库（入库时 @ REL_16_STABLE，现锁定
   REL_16_16，逐文件哈希已核）；bison 3.8.2 直通验证
   （519 终端 / 3285 规则 / 6223 状态 / 0 冲突）。
2. regen 增加 `pg` 子流程：bison 直接跑 gram.y → 从 gram.tab.c 提取
   yytname/yydefact/yydefgoto/yypact/yypgoto/yytable/yycheck/yyr1/yyr2 +
   `#define YYNTOKENS/YYNRULES/YYNSTATES/YYERROR_ACTION/YYACCEPT_ACTION/
   YYUNDEFTOK/YYMAXUTOK` 等常量（提取器原型见 regen.rs 的 sqlite 流程，同一
   find_array_body 可复用；注意 PG 表用 yytype_int16/int，含 yytranslate 需跳过）；
3. 运行时：bison 语义查表后端（yypact/yydefact + yycheck 分发，约 150 行，与
   lemon 引擎并存为两个后端，sltt 的 fallback/wildcard 仅 SQLite 有）；
4. scan.l → Rust 词法器（最大风险点：token 流差分必须建——与 psql/libpg_query
   对齐；kwlist.h 关键字 + lex 测试语料）；
5. PG 回归语料：src/test/regress/sql/ 核心 10 文件（select/joins/union/subselect/
   aggregates/with/insert/update/delete/…）作为验收语料；窗口 frame EXCLUDE golden；
6. pgAST 从 parsenodes.h 机械生成（NodeTag → enum，字段平移），动作按 gram.y
   规则号直译（makeNode→结构体构造、List→Vec、pstrdup→String）。

## P2 入口

- grammar/mysql/ 用 `scripts/fetch-grammar.sh mysql` 下载（锁定 mysql-8.0.46：
  sql_yacc.yy / sql_lex.h / sql_lex.cc / lex.h）；注意 `%expect 63`、
  mid-rule action 的 `$@n` 规则、手写词法器与 GPLv2 许可证边界；
- bison 提取（sql_yacc.yy 即 bison 语法）；词法器移植 sql_lex.cc；
- MySQL 侧缺口形态 golden：SHOW VARIABLES LIKE、SET @a:=1、CAST … CHARACTER SET；
- 语料：官方文档示例语句清单 + 逐构造覆盖率账本（本文件更新），不许假装完成。
