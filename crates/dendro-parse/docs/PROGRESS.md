# dendro-parse 进度账本

> 保证中断可续：每阶段完成必须更新本文件并提交。
> 机制（2026-11-26 修订定案）：goyacc / libpg_query 式一步直译——上游 .y/.l 直接翻译为
> Rust（表数据 + 栈机器 + 动作分派 + 上游节点镜像 AST），不走中间通用语法树态。
> （已否决：剥 C 动作出通用产生式树、语义事后 lowering 的中间态方案。）

## 再生成命令（regen）

```bash
# SQLite（需 bison 3.8.2；产出 src/dialect/slt/{tables_gen.rs,rules_gen.rs}）
cargo run -p dendro-parse --bin regen -- sqlite
```

中间产物（Bison 语法转换文件、bison 生成的 C）写入 `/tmp/dendro-parse-regen/`，
不入库；只有最终 Rust 数据表入库。

## 阶段状态

| 阶段 | 状态 | 说明 |
|---|---|---|
| P0 SQLite 全链路 | 🚧 进行中 | 试点方言：parse.y + tokenize.c 直译 |
| P1 PG | ⬜ 未开始 | gram.y + scan.l 直译（最大风险点：scan.l 语义移植）；回归语料核心 10 文件 |
| P2 MySQL | ⬜ 未开始 | sql_yacc.yy 直译；按可解析语句覆盖率列已支持/未支持清单，不许假装完成 |

## P0（SQLite 3.50.4）细分

| 步骤 | 状态 | 说明 |
|---|---|---|
| 上游语料入库（parse.y/tokenize.c/mkkeywordhash.c @ version-3.50.4） | ✅ | grammar/sqlite/ |
| regen：Lemon→Bison 转换 + bison 表提取为 Rust 数据 | 🚧 | 含 %ifdef/%ifndef/%if 求值、%token_class 展开、%fallback/%wildcard 元数据 |
| 词法器移植（tokenize.c → Rust） | ⬜ | 含 WINDOW/OVER/FILTER 上下文分析、QNUMBER（数字分隔符 `_`） |
| LALR 运行时栈机器（bison 表驱动） | ⬜ | 移植 bison 运行时查表语义 + lemon %fallback/%wildcard/EOF 注入 |
| sltAST（镜像 sqlite3 Expr/Select 链）+ 动作直译 | ⬜ | 未翻译动作的产生式 → Unsupported（带产生式名） |
| 验收测试 | ⬜ | slt 语料（274 条）100% 解析；7 缺口形态 golden；round-trip 不动点；错误位置；oracle 烟雾 |

### 机制修订记录（2026-11-26）

- 否决中间通用语法树态（剥动作→产生式树→事后 lowering）；改走 goyacc 式直译：
  上游动作逐条翻译为 Rust 动作，AST 类型镜像上游节点模型（SQLite Expr/Select 链、
  PG parsenodes.h、MySQL PT_*）。验收标准不变，golden 比对对象升级为强类型 AST
  调试渲染。
- LALR 表来源：bison 3.8.2（现成生成器产出纯数据，符合 ADR"表是数据、语法改动只重生成表"）。
  冲突语义即 bison 语义（移进优先），冲突数与 bison 报告天然一致，记入本文件。

## 已支持 / 未支持清单（P0 SQLite，随动作翻译推进更新）

- 待动作翻译完成后按产生式族登记。

## 续作入口

1. `cargo run -p dendro-parse --bin regen -- sqlite` 重生成表；
2. 按上表推进未完成步骤；提交纪律：中文 conventional commits、原子提交；
3. P1 入口：下载 gram.y / scan.l / kwlist.h（REL_16_STABLE）到 grammar/pg/，
   复用 regen 工具链（Bison 语法直接可用，无需 Lemon 转换；词法器走 scan.l 翻译）。
