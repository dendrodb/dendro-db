# dendro-ir

Dendro IR v2 的 SSA 核心：MLIR/LLVM 风格 `Module / Region / Block / Operation / Value`。
本 crate **独立、无 IO、无第三方依赖**，不依赖 `dendro-sql` / `dendro-core` / `dendro-parse` /
`sqlparser`。依赖方向：`dialect AST → dendro-sql lowering → dendro-ir`。

设计：`docs/DESIGN-ir-v2-ssa.md`。

## 当前状态（P1a）

- [x] 核心 SSA 数据模型（arena id、单定义、block 参数、嵌套 region 结构）；
- [x] `std.return` / `std.filter` 最小类型检查 + 保守 intra-block dominance verifier；
- [x] MLIR-like pretty 文本：print + parse + round-trip；
- [x] S-expression canonical 文本：print + parse + round-trip；
- [ ] `Plan ↔ SSA` 双向转换（在 `dendro-sql` 侧，下一步）；
- [ ] 多 block / 控制流 / 递归 CTE 的 parse（结构已支持，parser 暂只接受单 block）；
- [ ] 能力表 / legalization（`regen-caps`，后续阶段）。

## 用法

```rust
use dendro_ir::{Module, Type, verify};
use dendro_ir::text::{print_pretty, parse_sexp};

let mut m = Module::new();
let (_f, entry) = m.add_function("q", vec![Type::I64], Type::I64);
let arg = m.functions[0].args[0];
m.add_op(entry, "std.return", vec![arg], vec![], Default::default(), vec![]);
verify(&m).unwrap();

let text = print_pretty(&m);
let parsed = parse_sexp(&print_sexp(&m)).unwrap();
assert_eq!(parsed, m);
```

P1a parser 只覆盖单 block、无嵌套 region 的函数；printer 已能打印多 block 结构。
在 `Plan ↔ SSA` 转换落地前，不要把本 crate 当作完整 SQL IR 使用。
