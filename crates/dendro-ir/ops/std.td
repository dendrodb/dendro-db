// Dendro IR `std` dialect op definitions: restricted TableGen-like DSL.
//
// This file is the single source of truth for op names, operand/result
// constraints, traits, portability and (future) assembly formats.  The Rust
// table in `src/ops_gen.rs` is generated from this directory and committed:
//
//   cargo run -p dendro-ir --bin regen-ops                  # regenerate ops_gen.rs
//   cargo run -p dendro-ir --bin regen-ops -- --check      # CI / test staleness gate
//
// Grammar (deliberately small; no TableGen inheritance, no multiclass):
//
//   def <Name> : Std_Type<"<key>">;
//   def <Name> : Std_Op<"<dialect.op>", [<Trait>, ...]> {
//     let arguments = (ins [Optional<|Variadic<]C:$name, ...]);
//     let results = (outs ...);
//     let portability = "standard" | "portable" | "internal" | "dialect:<id>";
//     let assemblyFormat = "...";   // kept verbatim; P1c does not generate parsers
//   }
//
// Constraint keys are declared before use.  Precedence in the verifier is:
// Any > AnyOf<...> > Plan|Rel|Bool|Expr|Table|Token.  `AnyOf` is a union
// written inline at the port.
//
// Migration note (P1c-1): two relational representations coexist.  The v1
// structural bridge (`dendro-sql/src/ssa_bridge.rs`) lowers every `Plan`
// variant to `!plan` values, while the P1a typed example and future typed
// lowering use `!rel<...>`.  Ports touched by both layers are therefore
// declared `AnyOf<Plan, Rel>` instead of silently accepting either under one
// name.  P5 collapses this to `Rel`.
//
// TODO(P1c-2): the opaque `std.expr` op is replaced by expression SSA ops
// (const/column/binary/unary/cast/function/case/...).  Do not register those
// names here before the lowering exists: the registry must not claim ops the
// bridge cannot build.

// ---------------------------------------------------------------------------
// Constraint declarations (verifier match keys)
// ---------------------------------------------------------------------------

def Plan  : Std_Type<"plan">;   // v1 structural bridge relation: !plan
def Rel   : Std_Type<"rel">;    // typed relation: !rel<...>
def Bool  : Std_Type<"bool">;   // predicate / condition
def Expr  : Std_Type<"expr">;   // opaque scalar expression (P1c-1); SSA in P1c-2
def Table : Std_Type<"table">;  // table symbol: !table<...>
def Token : Std_Type<"token">;  // effect token (DDL/DML serialization)
def Any   : Std_Type<"any">;    // no constraint (constants, terminators, ...)

// ---------------------------------------------------------------------------
// Relational ops (P1b `Plan` variants)
// ---------------------------------------------------------------------------

def Std_Values : Std_Op<"std.values", [Pure]> {
  let arguments = (ins);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "attr-dict `:` type($result)";
}

def Std_Scan : Std_Op<"std.scan", [Pure]> {
  // P1b carries the table name + as-of version in attributes and takes no
  // operand; the typed form passes the table symbol explicitly.
  let arguments = (ins Optional<Table>:$table);
  let results = (outs AnyOf<Plan, Rel>:$result);
  let portability = "portable";
  let assemblyFormat = "($table^)? attr-dict `:` type($result)";
}

def Std_Filter : Std_Op<"std.filter", [Pure]> {
  let arguments = (ins AnyOf<Plan, Rel>:$input, Bool:$pred);
  let results = (outs AnyOf<Plan, Rel>:$result);
  let portability = "standard";
  let assemblyFormat = "$input `,` $pred attr-dict `:` type($result)";
}

def Std_Join : Std_Op<"std.join", [Pure]> {
  let arguments = (ins Plan:$left, Plan:$right, Bool:$on);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "$left `,` $right `,` $on attr-dict `:` type($result)";
}

def Std_SemiJoin : Std_Op<"std.semi_join", [Pure]> {
  let arguments = (ins Plan:$input, Plan:$sub, Expr:$key);
  let results = (outs Plan:$result);
  let portability = "internal";
  let assemblyFormat = "$input `,` $sub `,` $key attr-dict `:` type($result)";
}

def Std_Aggregate : Std_Op<"std.aggregate", [Pure]> {
  let arguments = (ins Plan:$input);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "$input attr-dict `:` type($result)";
}

def Std_Distinct : Std_Op<"std.distinct", [Pure]> {
  let arguments = (ins Plan:$input);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "$input attr-dict `:` type($result)";
}

def Std_Window : Std_Op<"std.window", [Pure]> {
  let arguments = (ins Plan:$input);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "$input attr-dict `:` type($result)";
}

def Std_Cte : Std_Op<"std.cte", [Pure]> {
  // P1c-1: non-recursive CTE as two operands (`plan` is the CTE body, `body`
  // the consuming query).  Recursive CTE uses region/block-arg form later.
  let arguments = (ins Plan:$plan, Plan:$body);
  let results = (outs Plan:$result);
  let portability = "portable";
  let assemblyFormat = "$plan `,` $body attr-dict `:` type($result)";
}

def Std_SubqueryScan : Std_Op<"std.subquery_scan", [Pure]> {
  let arguments = (ins Plan:$plan);
  let results = (outs Plan:$result);
  let portability = "portable";
  let assemblyFormat = "$plan attr-dict `:` type($result)";
}

def Std_IterativeScan : Std_Op<"std.iterative_scan", [Pure]> {
  let arguments = (ins Plan:$base, Plan:$recursive);
  let results = (outs Plan:$result);
  let portability = "internal";
  let assemblyFormat = "$base `,` $recursive attr-dict `:` type($result)";
}

def Std_Project : Std_Op<"std.project", [Pure]> {
  let arguments = (ins Plan:$input);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "$input attr-dict `:` type($result)";
}

def Std_Sort : Std_Op<"std.sort", [Pure]> {
  let arguments = (ins Plan:$input);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "$input attr-dict `:` type($result)";
}

def Std_Limit : Std_Op<"std.limit", [Pure]> {
  let arguments = (ins Plan:$input);
  let results = (outs Plan:$result);
  let portability = "portable";
  let assemblyFormat = "$input attr-dict `:` type($result)";
}

def Std_SetOp : Std_Op<"std.setop", [Pure]> {
  let arguments = (ins Plan:$left, Plan:$right);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "$left `,` $right attr-dict `:` type($result)";
}

// ---------------------------------------------------------------------------
// Scalar / structural ops
// ---------------------------------------------------------------------------

def Std_Expr : Std_Op<"std.expr", [Pure]> {
  // Opaque `sqlparser::ast::Expr` display text in the `text` attribute.
  // Predicates carry !bool, all other expressions !expr.  P1c-2 replaces this
  // with real expression SSA; until then this is the only expression op.
  let arguments = (ins);
  let results = (outs AnyOf<Bool, Expr>:$result);
  let portability = "portable";
  let assemblyFormat = "attr-dict `:` type($result)";
}

def Std_Const : Std_Op<"std.const", [Pure]> {
  let arguments = (ins);
  let results = (outs Any:$result);
  let portability = "portable";
  let assemblyFormat = "attr-dict `:` type($result)";
}

// ---------------------------------------------------------------------------
// Terminators
// ---------------------------------------------------------------------------

def Std_Return : Std_Op<"std.return", [Terminator]> {
  let arguments = (ins Any:$value);
  let results = (outs);
  let portability = "internal";
  let assemblyFormat = "$value attr-dict";
}

def Std_Yield : Std_Op<"std.yield", [Terminator]> {
  let arguments = (ins Variadic<Any>:$values);
  let results = (outs);
  let portability = "internal";
  let assemblyFormat = "$values attr-dict";
}

def Std_Br : Std_Op<"std.br", [Terminator]> {
  // TODO(P1c): model successors explicitly; P1a only needs the terminator
  // name, so branch targets are not represented as operands yet.
  let arguments = (ins Variadic<Any>:$operands);
  let results = (outs);
  let portability = "internal";
  let assemblyFormat = "$operands attr-dict";
}

def Std_CondBr : Std_Op<"std.cond_br", [Terminator]> {
  // TODO(P1c): same successor caveat as `std.br`.
  let arguments = (ins Bool:$cond, Variadic<Any>:$operands);
  let results = (outs);
  let portability = "internal";
  let assemblyFormat = "$cond `,` $operands attr-dict";
}

def Std_Unreachable : Std_Op<"std.unreachable", [Terminator]> {
  let arguments = (ins);
  let results = (outs);
  let portability = "internal";
  let assemblyFormat = "attr-dict";
}
