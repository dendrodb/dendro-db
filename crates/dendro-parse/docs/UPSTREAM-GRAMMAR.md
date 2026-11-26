# 上游语法文件：锁定、获取与再生成

> 本文是 `grammar/` 下上游文件的唯一说明。版本事实以
> [`grammar/upstreams.tsv`](../grammar/upstreams.tsv) 为准；
> 获取/校验只走 [`scripts/fetch-grammar.sh`](../scripts/fetch-grammar.sh)。

## 1. 当前锁定版本（2026-11-26 核对）

| 方言 | 锁定 ref（不可变 tag） | 上游仓库 | 已入库文件 | 表生成工具 |
|---|---|---|---|---|
| SQLite | `version-3.50.4` | `sqlite/sqlite` | `parse.y` `tokenize.c` `mkkeywordhash.c` `lemon.c` `lempar.c` | 上游 `lemon`（仓内编译） |
| PostgreSQL | `REL_16_16` | `postgres/postgres` | `gram.y` `scan.l` `kwlist.h` | `bison 3.8.2` |
| MySQL | `mysql-8.0.46` | `mysql/mysql-server` | **尚未入库**（P2 再抓） | `bison`（P2 定版） |

- `REL_16_STABLE` 是分支，会随小版本漂移。此前入库的 PG 三件套哈希与
  `REL_16_16` 完全一致；从本次起锁 tag，不再锁分支。
- `parse.y` / `gram.y` 的注释头写的是上游版本，**不是**本项目的版本号；
  生成物头部的来源以本表和 `upstreams.tsv` 为准。
- 只抓单文件（GitHub `raw.githubusercontent.com`），不下载 tarball；`ast`
  阶段文件（`parsenodes.h` 等）默认不抓。

## 2. 命令

在仓库根或任意目录执行（脚本自行定位 crate）：

```bash
# 校验本地与锁定 ref 是否一致（CI / 升级前；有漂移或缺失退出 1）
crates/dendro-parse/scripts/fetch-grammar.sh --check sqlite pg

# 抓取/更新当前阶段（core）文件；内容相同则跳过
crates/dendro-parse/scripts/fetch-grammar.sh pg
crates/dendro-parse/scripts/fetch-grammar.sh sqlite

# AST / 动作直译阶段才需要的头文件
crates/dendro-parse/scripts/fetch-grammar.sh --stage ast pg

# 临时试新版本（不改锁定表）
crates/dendro-parse/scripts/fetch-grammar.sh --ref pg=REL_16_17 pg

# 看锁定表
crates/dendro-parse/scripts/fetch-grammar.sh --list
```

脚本行为：

- 先全部下载到临时目录并做非空/HTML 错误页校验，全部成功后才原子落盘；
  中途失败不会留下半更新。
- 默认 `--stage core`；`--dest` 可指向临时目录做演练。
- 不调用 `regen`，不修改 `*_gen.rs`，不自动追最新版。
- 依赖 `curl`（或 `wget`）、`sha256sum`（或 `shasum`）、`cmp`。

## 3. 升级一个方言的标准流程

1. 改 `grammar/upstreams.tsv` 中该方言**所有行**的 `ref`（不要只改一行）。
2. `fetch-grammar.sh --check <dialect>` 确认能下载；再执行不带 `--check`
   的命令落盘。
3. `git diff --stat crates/dendro-parse/grammar/<dialect>` 看规模，**不要把
   大文件内容贴进对话**；需要看差异用 `git diff -- <file> | head -200`。
4. 再生成（构建内存上限 16G+；运行时才用 1G/2G，见 HANDOFF）：
   ```bash
   cargo run -p dendro-parse --bin regen -- <dialect>
   ```
5. `cargo test -p dendro-parse`；同时核对 regen 打印的规则数/状态数/冲突数。
   regen 对规则数、规则 LHS/RHS 长度、关键字 token 做交叉校验，**不一致会
   拒绝产出**——这是升级时的第一道闸，不要绕过。
6. 结果写 `PROGRESS.md`；行为差异写 `DEVIATIONS.md`；原子提交。
7. 若只更新了 `lemon.c`/`gram.y` 而表未变，仍要跑一遍 regen/测试，确认
   工具版本与表格式没有隐性变化。

回退：锁定表改回旧 ref，重跑 fetch + regen + 测试。上游 tag 不可变，回退
可复现。

## 4. 当前生成过程的困难（按方言）

### 4.1 通用难点

- **表生成与动作直译是两条难度完全不同的战线。** LALR 表可以由上游同款
  工具机械生成并逐值提取；但 `.y` 里的 C 动作引用 `makeNode`、`List`、
  `pstrdup`、`pstate`、`THD` 等大量服务端类型。表能生成，不等于语义动作能
  编译；动作直译是主要工作量。
- **上游文件不是自包含的。** `gram.y`/`scan.l`/`sql_yacc.yy` 只声明语法与
  词法，真正的语义依赖头文件。`core` 阶段只需语法文件；`ast` 阶段才抓
  `parsenodes.h` 等，避免把整个上游仓库搬进来。
- **生成物是文本提取，工具版本敏感。** bison 3.8 与旧版在数组布局、
  `yytranslate`、`yypact` 哨兵、token 外部码上可能不同；lemon 是仓内源码，
  但必须每次按当前源码重新编译（见 4.2）。工具版本要随账本记录。
- **规则编号是三套编号的桥接。** bison 有 `$accept` 和（若出现）mid-rule
  action 生成的匿名规则；lemon 把“有动作规则”排在“无动作规则”前。
  regen 必须让扫描编号与生成表编号逐条对齐，否则动作会挂错规则。
- **没有廉价 oracle。** PG 的 token 差分目前是人工对照 `scan.l` 核验的
  目标序列（`tests/pg_token_diff.rs`），不是独立实现给出的 oracle；MySQL
  连这样的 harness 都还没有。语料全绿只能证明“与目标序列一致”，不能证明
  “与上游服务器逐 token 一致”。
- **许可证。** SQLite 是 public domain；PostgreSQL 是 PostgreSQL License
  （宽松）；**MySQL 是 GPLv2**。本项目是 Apache-2.0，直接把 MySQL 语法表/
  动作翻译产物分发进发布物可能有许可证冲突，P2 前必须做法律/分发决策，
  不能只当技术问题。

### 4.2 SQLite

- 上游用 **lemon**，不是 bison。表必须由仓内 `lemon.c` 编译后对 `parse.y`
  生成，才能保持冲突裁决与 SQLite 语义一致（DEVIATIONS D-1 的实测结论）。
- `parse.y` 含 `%fallback`、`%wildcard`、`{NEVER-REDUCE}` 等 lemon 专有
  语义，bison 没有；这些不能展开进语法，否则改变语言/冲突形状，只能作为
  元数据带到 Rust 运行时。
- 关键字表没有独立数据文件：关键字写在 `tool/mkkeywordhash.c` 里，上游
  构建时才生成 `keywordhash.h`。regen 只能扫 `mkkeywordhash.c` 提取。
- 词法器是手写 C（`tokenize.c`），包含上下文分析、fallback token、EOF
  注入；`SQLITE_OMIT_*` / `SQLITE_ENABLE_*` 会改变语法面（例如 ORDERED SET
  AGGREGATES 默认未编译）。
- **已修（本次）**：`regen_sqlite` 原来只在 `/tmp/.../lemon` 不存在时编译，
  升级 `lemon.c` 后会静默复用旧 lemon。现在每次 regen 都从当前源码重编，
  代价是一次 `cc`（亚秒级），换取升级流程不会生成错表。
- oracle 版本差：语料基线由 python sqlite3 3.46.1 生成，而上游是 3.50.4；
  新语法（QNUMBER `_` 等）在 oracle 侧会被拒，见 DEVIATIONS D-8。

### 4.3 PostgreSQL

- `gram.y` 18,915 行、3285 条规则、6223 状态、519 终端，`%prec` 58 处；
  表数组大，但提取本身已跑通。真正的风险在动作层（3285 条规则逐族直译）。
- bison 生成的表是 `yytype_int16`/`int` 混合，`YYPACT_NINF`/`YYTABLE_NINF`
  哨兵、`yytranslate`、token 外部码（258 起）与符号号不是一回事；提取器
  必须按生成 C 的实际类型与宏走，不能假设固定宽度。
- `scan.l` 是 flex 语法：11 个排他状态、`yyless`/`yymore`、`%option
  reentrant`、`%top`、编码/代理对；词法器移植要复刻最长匹配与状态机。
- **`base_yylex` 是隐藏协议层。** PG 解析器不是直接吃 lexer token：
  `NOT`/`WITH`/`NULLS`/`FORMAT` 等会在前瞻后改写成 `*_LA`，`U&'...'` 还要
  带 `UESCAPE`。当前移植已在 `PgLexer::next_token` 内实现；升级时必须逐条
  对照 `parser.c`，否则语法表没错但语句会错位。
- `kwlist.h` 是四元组（词、token、分类、bare-label）；分类影响 `ColId`
  能否当标识符，不能只存“关键字→token”。
- 回归语料在 `src/test/regress/sql/`，混有 psql 元命令与期望输出，不能
  直接喂解析器；需要抽取/预处理，且 `standard_conforming_strings`、
  `backslash_quote` 等 GUC 默认值会影响词法。
- AST 不是小工程：`parsenodes.h` 4,055 行、`primnodes.h` 2,050 行；NodeTag
  → enum、字段平移、`List`→`Vec`、`makeNode`→结构体构造，需要机械生成 +
  人工校正。

### 4.4 MySQL（P2，尚未开始）

- `sql_yacc.yy` 18,297 行，`sql_lex.h` 4,852 行，`sql_lex.cc` 5,164 行，
  `lex.h` 约 920 行；体量与 PG 相当，但耦合服务端类型更深。
- **`%expect 63`**：MySQL 有意保留 63 个 shift/reduce 冲突（靠优先级裁决）。
  PG regen 里“stderr 出现 conflict 就失败”的逻辑**不能照搬**；必须按
  `%expect` 精确核对，否则每次都会误报。
- `%parse-param { THD *YYTHD }`、`%lex-param`、`%define api.pure`，动作是
  C++，语义值大量是 `Parse_tree_node*`/`LEX` 符号；mid-rule action 会产生
  `$@n` 匿名规则，规则扫描器必须能对齐 bison 的编号。
- 词法器不是 flex：手写 `sql_lex.cc`，有 `MY_LEX_*` 状态、字符集/排序规则、
  `sql_mode`（ANSI_QUOTES / NO_BACKSLASH_ESCAPES 等）、`/*! ... */` 版本
  注释、`/*+ ... */` optimizer hint、反引号标识符。比 `scan.l` 更难。
- 关键字在 `lex.h`（`SYM(...)` 宏），上游构建时才生成 `lex_hash.h`；不能
  下载生成物，必须从 `lex.h` 自建映射。
- 8.0 / 8.4 LTS / 9.x 的语法面有差异（8.0 已进入 EOL 周期）。P2 必须先
  定版本，再按本文流程锁 ref；不要用“最新 master”。
- **许可证是 P2 的开工前置条件**（见 4.1 最后一条）。

## 5. 不做什么

- 不把上游整仓 vendoring 进来；只保留生成/直译真正需要的文件。
- 不在 `fetch` 里自动 `regen` 或自动改代码；升级必须留下人工 review 的
  diff 与账本记录。
- 不用“最新版”替换锁定版；版本变更是显式提交。
