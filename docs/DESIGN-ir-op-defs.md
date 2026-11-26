# 设计附注：IR Op/Type 定义文件与生成器（TableGen 类比）

> 参考：MLIR `mlir-tblgen` / TableGen `.td`；LLVM `llvm-tblgen`。本附注不改变
> `DESIGN-ir-v2-ssa.md` 的 SSA/方言/迁移设计，只补“Op/Type 定义从哪来”。

## 1. MLIR 的实际机制（核对本地 LLVM 源码）

本地源码：`~/src.npu/amd_npu/refs/FastFlow-SDK/projects/llvm-project`。

- dialect/op/type/attr 写在 `.td`（TableGen）里，例如
  `mlir/include/mlir/Dialect/Arith/IR/ArithOps.td`：
  ```tablegen
  class Arith_BinaryOp<string mnemonic, list<Trait> traits = []> :
      Arith_ArithOp<mnemonic, traits> {
    let assemblyFormat = "$lhs `,` $rhs attr-dict `:` type($result)";
  }

  def Arith_AddIOp : Arith_IntBinaryOpWithOverflowFlags<"addi", ...>;
  ```
- CMake `add_mlir_dialect` 调 `mlir_tablegen`：
  `mlir-tblgen -gen-op-decls` → `*.h.inc`，`-gen-op-defs` → `*.cpp.inc`；
  另有 `-gen-typedef/-gen-attrdef/-gen-dialect-*/-gen-rewriters/-gen-pass-*` 等。
- 生成的 C++ 包含 op 类、builders、verifier、parser/printer（`assemblyFormat`）、
  trait/接口 glue；手写代码只写 dialect 注册和少量自定义逻辑。
- **LLVM 核心 IR 类本身是手写的**（`llvm/include/llvm/IR/Instruction.h` 等）；
  TableGen 在 LLVM 更多用于 intrinsics（`Intrinsics.td`）和 codegen pattern。
  所以“LLVM/MLIR 都靠 tdgen 生成 IR 类”并不准确：MLIR 的 op 定义高度 TableGen 化，
  LLVM 的核心 IR 类不是。

## 2. dendro-ir 采用什么

不引入 C++ `mlir-tblgen`，用**受限 TableGen-like DSL** + Rust 生成器 `regen-ops`：

```text
crates/dendro-ir/ops/
  std.td
  pg.td
  mysql.td
  sqlite.td
        │  cargo run -p dendro-ir --bin regen-ops
        ▼
crates/dendro-ir/src/ops_gen.rs      # OpInfo/约束/端口/可移植性/trait
crates/dendro-ir/src/build_gen.rs    # typed builder（可选）
crates/dendro-ir/src/verify_gen.rs   # 每 op 的结构/类型检查片段
crates/dendro-ir/src/caps_keys_gen.rs
```

DSL 只支持我们真正需要的子集：

```tablegen
def Std_Filter : Std_Op<"std.filter", [Pure]> {
  let arguments = (ins Rel:$input, Bool:$pred);
  let results = (outs Rel:$result);
  let portability = "portable";
  let assemblyFormat = "$input `,` $pred attr-dict `:` type($result)";
}
```

生成物必须提交（与 regen 的 LALR 表同纪律）；`regen-ops` 校验：

- Op 名唯一、namespace 合法；
- 操作数/结果约束引用的 Type 已注册；
- trait/portability/能力表 key 合法；
- 生成物带 `source_hash`，定义改动必须伴随生成物 diff。

## 3. 分阶段落地

- **P1b（进行中）**：先用通用 `std.*` Op 名做 `Plan ↔ SSA` 结构桥；不引入生成器，
  避免和 subagent 的桥接冲突。
- **P1c**：引入 `ops/std.td` + `regen-ops`，先生成 OpInfo/builder/verifier；
  两个文本格式的 op 名/类型名从同一注册表读取，禁止手写两套。
- **P4**：能力表 key、`Portability`、`repair/legalize` 规则从同一 `.td` 派生；
  `regen-caps` 与 `regen-ops` 共用 Op 注册表校验。

`assemblyFormat` 的完整 parser 生成放到 P4 之后；P1c 先保证“定义是单一事实源”，
文本 parser/printer 仍用通用格式，逐步把 op 专属语法搬进生成器。

## 4. 与 rustc 的关系

- `rustc` 不通过 TableGen 定义 LLVM IR；`rustc_codegen_llvm` 用 `rustc_llvm`
  （C++ shim + Rust FFI）调用 LLVM C++ API 生成 IR；MIR/THIR 是 Rust 自己的 IR。
- 可借鉴的是**分层**：Rust 高层 IR（MIR/THIR）→ 低层 IR（LLVM IR），
  以及 FFI/生成 wrapper 的边界；不是“把 LLVM IR 直接导入 Rust 类型系统”。
- 对 dendro-ir：SSA 核心用 Rust 原生 arena/ID；若以后需要读 LLVM `.ll`/MLIR bytecode，
  可参考 `llvm-ir`/`melior` 的解析器，但不作为核心依赖。

## 5. 结论

- MLIR 的“定义文件 → 生成”机制是对的，值得采用；但用**受限 TableGen-like DSL +
  自研 Rust regen**，不引入 C++ TableGen/MLIR 依赖。
- P1b 先完成结构桥；P1c 再把 Op/Type 定义收敛到 `.td` + 生成物；
  P4 的能力表/legalization 从同一定义源派生。
