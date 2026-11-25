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

## D-3（空位，随发现追加）
