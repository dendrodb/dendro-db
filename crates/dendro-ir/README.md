# dendro-ir

Dendro IR v2 的 SSA 核心：MLIR/LLVM 风格 `Module / Region / Block / Operation / Value`。
本 crate **独立、无 IO、无第三方依赖**，不依赖 `dendro-sql` / `dendro-core` / `dendro-parse` /
`sqlparser`。依赖方向：`dialect AST → dendro-sql lowering → dendro-ir`。

设计：`docs/DESIGN-ir-v2-ssa.md`；定义文件机制：`docs/DESIGN-ir-op-defs.md`。

## 当前状态

- [x] P1a：核心 SSA 数据模型（arena id、单定义、block 参数、嵌套 region 结构）；
- [x] P1a：MLIR-like pretty 文本 + S-expression canonical 文本的 print/parse/round-trip；
- [x] P1c-1：受限 TableGen-like DSL `ops/std.td` + `regen-ops` 生成器 + 提交生成物
  `src/ops_gen.rs`（22 个 Op，带 `source_hash`；`regen-ops -- --check` 检测过期）；
- [x] P1c-1：verifier 使用注册表——未注册 Op、operand/result arity、端口类型约束不符均报错；
- [ ] P1c-2：表达式 SSA（`std.expr` 仍是不透明的 `sqlparser::Expr` 文本属性）；
- [ ] 多 block / 控制流 / 递归 CTE 的 parse（结构已支持，parser 暂只接受单 block）；
- [ ] 能力表 / legalization（`regen-caps`，后续阶段）。

## Op 定义与生成

`ops/*.td` 是 Op 名字/端口的**单一事实源**；`src/ops_gen.rs` 由生成器写出并入库。
改定义后必须重新生成并提交生成物：

```sh
cargo run -p dendro-ir --bin regen-ops            # 重新生成 src/ops_gen.rs
cargo run -p dendro-ir --bin regen-ops -- --check # CI/测试：生成物是否过期
cargo run -p dendro-ir --bin regen-ops -- --stdout
```

DSL 只支持 `Std_Type`（约束声明）与 `Std_Op`（Op 定义）两种 def，body 仅
`arguments` / `results` / `portability` / `assemblyFormat` 四个字段；`Optional<>` /
`Variadic<>` / `AnyOf<A, B>` 可写在端口上。`assemblyFormat` 原样保留，P1c 不生成 parser。

## 用法

```rust
use dendro_ir::{lookup_op, Module, Type, verify};
use dendro_ir::text::{print_pretty, parse_sexp};

let info = lookup_op("std.filter").expect("registered in ops/std.td");
assert!(info.is_pure());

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
在 `Plan ↔ SSA` 转换与表达式 SSA 落地前，不要把本 crate 当作完整 SQL IR 使用。
