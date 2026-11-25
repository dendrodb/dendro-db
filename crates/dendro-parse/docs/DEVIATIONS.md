# dendro-parse DEVIATIONS——上游行为与本实现差异记录

> 纪律：任何"上游行为与我不同"的发现写进本文件。不许静默偏离。

## D-1 LALR 表由 bison 3.8.2 生成（上游 SQLite 用 lemon）

- 上游 SQLite 的解析器表由 lemon 生成；本项目按 ADR 用 bison 3.8.2 生成 LALR 表。
- lemon 与 bison 的冲突消解约定一致（移进优先；reduce/reduce 取靠前规则），
  `%nonassoc` 冲突均按错误动作处理；但两工具的 LALR 状态合并细节可能产生
  不同的冲突计数。以 bison 报告数为准（记入 PROGRESS.md），并以语料全绿为
  正确性验收——不逐状态对照 lemon。
- `%fallback` 与 `%wildcard` 是 lemon 特有指令：不在 bison 语法层展开（避免改变
  语言与冲突形状），而是作为元数据表带入 Rust 运行时，按 lemon 的
  parser 级语义实现（查表失败→fallback token 重试；wildcard 兜底移进）。
  与上游 lemon 行为对齐，非偏离。

## D-2 数字分隔符

- SQLite 3.50 起 `SQLITE_DIGIT_SEPARATOR` 为 `'_'`：`1_000` 是合法
  TK_QNUMBER 字面量。词法器移植已包含该语义。

## D-3 lemon 的"无动作单元规则"消除对动作层的影响

- lemon 对 `A ::= B`（单右部、无动作）做 direct-goto 消除：该规则**永不归约**，
  B 的栈条目直接充当 A（值语义 = lemon 默认 $1）。`cmdlist ::= ecmd`、
  `conslist ::= tcons`、`typetoken ::= typename` 等均属此类。
- 动作层适配：`cmdlist ::= cmdlist ecmd` 的 $1 可能是单条 Cmd 而非 Batch；
  `conslist_opt` 的 conslist 值可能是单个 TableConstraint（已归一为列表）。
- 与上游语义一致性：无动作规则的默认 $1 值语义与 lemon 相同，仅显式建树。

## D-4 jointype 挂载位与 ShiftJoinType

- lemon/sqlite3 把 joinop 的类型标志存到 joinop **左侧**的 SrcItem 上
  （`stl_prefix ::= seltablist joinop` 写 a[nSrc-1]）；sltAST 沿用同位。
- 上游 `from ::= FROM seltablist` 动作里的 sqlite3SrcListShiftJoinType 是
  代码生成层的修饰，不影响树形状，sltAST 未复刻（round-trip 的 JOIN 分隔符
  渲染按"前一项的 jointype"解释，与该约定一致）。

## D-5 IN 的常量折叠为保守近似

- 上游 `expr IN (…)` 动作对"单元素常量"折叠为 TK_EQ、空列表折叠为
  true/false 字面量；`sqlite3ExprIsConstant` 的判定依赖解析期标志集。
- sltAST 用保守结构树遍历近似（无列/变量/子查询/函数即视为常量）。
  极端形态（如含嵌套函数的"常量"）可能不折叠，形状与上游不同但语义等价、
  解析成败一致。已由语料全绿覆盖常规路径。

## D-6 GLOB/REGEXP 词法为 TK_LIKE_KW，靠 token 原文区分

- SQLite 的 mkkeywordhash 把 `glob`/`regexp` 都映射为 TK_LIKE_KW；
  上游 likeop 动作用 token **原文**做函数名（zToken="GLOB"/"REGEXP"/"LIKE"）。
- sltAST 沿用原文（大写规范化）作为 TK_LIKE_KW/GLOB/… 节点的 tok，
  EOp 由原文映射，lowering 侧可无损恢复。

## D-7 字符串/标识符的 zToken 保存去引号文本

- 上游 ExprAlloc 对引号 token 调 sqlite3Dequote 后存 u.zToken（去引号）；
  sltAST 的 SStr = { 去引号 text, 源区间 span }，与上游一致；
  blob/数字原文不经引号处理，原文保存。

## D-8 oracle 版本差（python sqlite3 3.46.1 vs 上游 3.50.4）

- 语料分类基线由 python 内置 sqlite3 3.46.1 生成（3.50 的新语法如 QNUMBER
  数字分隔符 `_` 在 oracle 侧会语法拒绝）。当前语料未踩到该差异面；
  若语料扩充踩到，在 tests/corpus_slt.rs 的豁免清单显式登记。

## D-9 字符串字面量节点保留 span、值去引号

- 上游 TK_STRING 的 zToken 含引号与否随版本/路径有差异；sltAST 统一
  text=去引号值 + span=原文区间，round-trip unparse 负责重建引号。

## D-10（空位，随发现追加）
