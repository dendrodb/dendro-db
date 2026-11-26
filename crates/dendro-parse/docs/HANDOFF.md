# HANDOFF：dendro-parse P1（PG）续作移交

> 移交原因：前任 agent 运行时两次 OOM 崩溃（第二次 2026-11-26）。本文档是**唯一交接面**：
> 接手 agent 从这里开始，配合 `PROGRESS.md`（阶段账本）与 `DEVIATIONS.md`（行为偏差账）。
> 分支 `feat/dendro-sql-frontend`。

## ⚠️ 资源纪律（编译期与运行期分离——两次 OOM 的直接对策）

**先分清两件事（上一版把 1G 套在每条 bash 上是错的，已纠正）：**

- **编译期**：允许 **16G+**（建议 `ulimit -v 16777216`，即 16G；不设上限也可以）。
  OOM 的主因是 workspace 全量构建 + 多 cargo 并发，不是 1G 本身。
- **运行期**：程序/被测目标按 **1G** 约束（`ulimit -v 1048576`；
  后续可能调 **2G** = `2097152`）。1G/2G 只用于**运行**，不要包 `cargo build`。

1. **上下文装载纪律**（真正的内存杠杆）：
   - 禁止整读大文件：`grammar/pg/gram.y`（18,915 行 / 484KB）、
     `grammar/mysql/sql_yacc.yy`（18,297 行）、`src/dialect/*/tables_gen.rs`
     （MB 级数组）。定位用 `grep -n`，取窗口用 `sed -n 'A,Bp'`，
     看形状用 `wc -l` / `head -N`；
   - 工具输出保持小：长输出一律接 `| head -N` / `| tail -N` / `| wc -l`；
   - 禁止把表数组、完整 AST 调试文本贴进对话。
2. **构建纪律**：
   - 只做定向构建：`cargo build -p dendro-parse` / `cargo test -p dendro-parse`；
   - workspace 全量构建仍禁止——理由是无谓的时间/峰值，不是 16G 不够；
   - 编译按 16G 跑，可正常并行（不要再强制 `CARGO_BUILD_JOBS=1`）：
     `bash -c 'ulimit -v 16777216; cargo test -p dendro-parse'`；
   - 要验证 **运行期** 1G：先 `cargo test -p dendro-parse --no-run`（16G 编译），
     再对产出的测试二进制包 `ulimit -v 1048576` 运行；
   - 运行期确实被 1G 卡死的步骤记入 PROGRESS.md，不许擅自抬高运行期上限；
     编译步骤若 16G 仍不够，记录峰值后再讨论，不静默改。
3. **并发纪律**：一次只跑一个后台任务；**禁止派生子 agent**；禁止多 cargo 同时跑
   （这是 OOM 的主要触发方式，与编译内存上限是两件事）。

## 上游语法文件（只下载需要的文件）

- 版本锁定在 `grammar/upstreams.tsv`；更新/校验：
  `scripts/fetch-grammar.sh --check sqlite pg` → `... pg` → `regen -- pg`。
- 困难清单、升级流程、许可证边界：`docs/UPSTREAM-GRAMMAR.md`（升级前必读）。

## 状态快照（2026-11-26 崩溃点）

### 已入库（git log 顶）

- P0 SQLite 全链路 ✅：lemon 本体产表（583 状态/409 规则/0 冲突，逐值对齐生成 C）+
  tokenize.c 词法移植 + lempar 引擎移植 + sltAST/409 动作直译 + 验收（slt 274 条
  vs python sqlite3 oracle 零错位；7 缺口中 SQLite 侧 5 个 golden；round-trip；错误 span）。
  DEVIATIONS D-1：bison 路线实测否决（r/r 裁决语义与 SQLite 相反）。
- P1 已提交：`2337f25` grammar/pg 三件套入库（入库时为 REL_16_STABLE；
  2026-11-26 解析为 **REL_16_16** 并逐文件哈希校验）；`dd2db67` bison 直通
  验证（519 终端/3285 规则/6223 状态/**0 冲突**）；`87ad908` regen pg 子流程
  （gram.y 表提取 + kwlist + 规则元数据）。版本与更新命令见
  `docs/UPSTREAM-GRAMMAR.md`。

### 未提交 WIP（崩溃遗留，**先审计再续用**——不许盲目丢弃或盲目信任）

| 文件 | 规模 | 内容 |
|---|---|---|
| `src/dialect/pg/lexer.rs` | 1181 行 | scan.l → Rust 词法器（主体完成度未知） |
| `tests/pg_token_diff.rs` | 447 行 | token 流差分 harness（目标序列人工对照 scan.l 核验） |
| `src/bin/regen.rs` | +58 行 | pg 表提取扩展 |
| `src/dialect/pg/tables_gen.rs` | +87 行 | PG 表数据 |
| `src/dialect/pg/mod.rs` | +1 行 | 模块接线 |

审计方法：`cargo test -p dendro-parse`（先看编译与既有 21 测试是否仍绿）→ 逐文件读
（大文件按窗口读）→ 判断完成度 → PROGRESS.md 记审计结论 → 有价值的保留续写，
错误的修复，垃圾的重写（delete-to-pass 禁止）。

> **2026-11-26 例行测试观察（不是完整审计）**：`tests/pg_token_diff.rs` 10 项中
> 3 绿 7 红；其中 `numbers_and_params` 在 `$1` 分支返回前没有推进 `self.pos`
> （`lexer.rs` 的 PARAM 分支），`tokenize` 无限 push 同一 token——1G 下报
> 1GiB 分配失败，16G 下报 16GiB 分配失败。审计时第一优先修这个（一行
> `self.pos = end` 即可止血），其余失败按 scan.l 逐条核对，不要因红灯直接删测试。

## 续作步骤（PROGRESS.md「P1 入口」为准，此处摘要）

1. ~~三件套入库~~ ✅；~~bison 直通验证~~ ✅；~~regen pg 表提取~~ ✅（WIP 待审计收尾）
2. **bison 查表运行时**（yypact/yydefact/yycheck 分发，~150 行，与 lemon 引擎并存）
3. **词法器收尾 + token 差分 harness 运行**（差分目标是人工对照 scan.l 核验的序列；
   dollar-quote / 操作符自解析 / E'' 转义 / unicode 标识符是重点样本）
4. **pgAST**：从 `parsenodes.h` 机械生成（NodeTag → Rust enum，字段平移；生成器进
   regen）
5. **动作直译**：gram.y 3285 规则按族分批——SELECT 族 → DML 族 → DDL 族 → utility 族，
   **每批一提交**，批内 golden（makeNode→结构体构造、List→Vec、pstrdup→String）
6. **验收**：PG 回归核心 10 文件（select/joins/union/subselect/aggregates/with/insert/
   update/delete/limit/transactions）全量解析或显式 Unsupported（带产生式名）；
   PG 缺口形态 golden：窗口 frame EXCLUDE、VACUUM (ANALYZE)、COMMENT ON、::cast、
   $$、DISTINCT ON、TABLESAMPLE、JSON 算子（->>/@>）、FILTER、ANY(ARRAY)

然后 P2 MySQL（PROGRESS.md「P2 入口」）：sql_yacc.yy 8.0 + sql_lex.h 关键字；缺口
golden（SHOW VARIABLES LIKE / SET @a:=1 / CAST … CHARACTER SET）；覆盖率账本如实。

## 验收与纪律（继承，不重申理由）

- 解析失败**响亮带位置**；不支持的产生式 → 显式 Unsupported；绝不静默错译
- 原子提交（中文 conventional commits），只涉 `crates/dendro-parse/**`
- PROGRESS.md 每阶段更新；行为差异进 DEVIATIONS.md；禁止 delete-to-pass
- 不碰 dendro-sql / dendro-core（其工作区有用户未提交 WIP）
- 最终交付后由主线做：dendro-sql 侧 lowering 接入 + G0 基线奇偶比对 + 全量门禁

## 给调度方的启动提示词模板

```
接手 /home/nzinfo/src.db/dendro 的 crates/dendro-parse P1 续作。
先读 crates/dendro-parse/docs/HANDOFF.md（唯一交接面；资源纪律是“编译 16G+、
运行 1G/2G”两套上限，不要混用），再读 PROGRESS.md、DEVIATIONS.md 与
UPSTREAM-GRAMMAR.md（上游文件锁定/更新流程）。
第一步：审计崩溃遗留 WIP（HANDOFF 有清单与审计方法），审计结论写入 PROGRESS.md。
然后按「续作步骤」推进 P1，完成后 P2。全部约束以 HANDOFF.md 为准。
```
