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
// P1c-2 replaces opaque `std.expr` in the *core* plan positions (filter pred,
// join on, semi-join key, project exprs, sort keys) with typed expression SSA
// ops (column/literal/binary/unary/cast/function/case/is_null/in_list/
// between/like/nested).  `std.expr` stays registered for reading modules
// produced by P1b; typed lowering never emits it.
//
// P1c-3 extends the same typed expression SSA to `std.aggregate` (GROUP BY keys
// and aggregate arguments) and `std.window` (call arguments, PARTITION BY and
// ORDER BY keys).  The operands after `input` are the expressions; attributes
// only carry grouping metadata and expression *indexes*, never expression text.
// `expr_layout = "ssa"` marks the typed layout so P1b/P1c-2 attribute-encoded
// modules remain decodable (see `dendro-sql/src/ssa_bridge.rs`).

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
  // P1c-2: the key is a scalar expression; boolean-valued expressions are
  // accepted because expression typing is structural (a comparison yields
  // !bool) and the verifier must not reject a legal key shape.
  let arguments = (ins Plan:$input, Plan:$sub, AnyOf<Expr, Bool>:$key);
  let results = (outs Plan:$result);
  let portability = "internal";
  let assemblyFormat = "$input `,` $sub `,` $key attr-dict `:` type($result)";
}

def Std_Aggregate : Std_Op<"std.aggregate", [Pure]> {
  // P1c-3: operands after `input` are `keys_len` group-key expressions
  // followed by one expression per aggregate argument, in `aggs.<i>` order.
  // Attributes: expr_layout = "ssa", keys_len, aggs_len, and per aggregate
  //   aggs.<i>.func / .distinct / .is_star / .display,
  //   aggs.<i>.arg_index = operand index of the argument (absent = COUNT(*)-
  //   like call with no argument).
  let arguments = (ins Plan:$input, Variadic<AnyOf<Expr, Bool>>:$exprs);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "$input `,` $exprs attr-dict `:` type($result)";
}

def Std_Distinct : Std_Op<"std.distinct", [Pure]> {
  let arguments = (ins Plan:$input);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "$input attr-dict `:` type($result)";
}

def Std_Window : Std_Op<"std.window", [Pure]> {
  // P1c-3: operands after `input` are, per call in order: the optional call
  // argument, then `partition_len` PARTITION BY expressions, then `order_len`
  // ORDER BY expressions.  Attributes: expr_layout = "ssa", calls_len, and per
  // call calls.<i>.func / .synth_col / .display, calls.<i>.arg_index (absent =
  // no argument), calls.<i>.partition_len, calls.<i>.order_len and
  // calls.<i>.order.<j>.asc.
  let arguments = (ins Plan:$input, Variadic<AnyOf<Expr, Bool>>:$exprs);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "$input `,` $exprs attr-dict `:` type($result)";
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
  // P1c-2: projected expressions are SSA operands after `input`; output names,
  // `wildcard` and qualified `prefixes` stay attributes.
  let arguments = (ins Plan:$input, Variadic<AnyOf<Expr, Bool>>:$exprs);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "$input `,` $exprs attr-dict `:` type($result)";
}

def Std_Sort : Std_Op<"std.sort", [Pure]> {
  // P1c-2: sort keys are SSA operands after `input`; ascending flags are
  // attributes (`sort_keys.<i>.asc`) parallel to the key operands.
  let arguments = (ins Plan:$input, Variadic<AnyOf<Expr, Bool>>:$keys);
  let results = (outs Plan:$result);
  let portability = "standard";
  let assemblyFormat = "$input `,` $keys attr-dict `:` type($result)";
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

def Std_Upsert : Std_Op<"std.upsert", [Pure]> {
  // Portable `INSERT ... ON CONFLICT` shape.  `input` is the insert source;
  // the variadic expressions are conflict-target/assignment operands.  P4a
  // only registers the op and its per-target capability mapping; the actual
  // lowering/emit lands in P4b.
  let arguments = (ins AnyOf<Plan, Rel>:$input, Variadic<AnyOf<Expr, Bool>>:$exprs);
  let results = (outs AnyOf<Plan, Rel>:$result);
  let portability = "portable";
  let assemblyFormat = "$input `,` $exprs attr-dict `:` type($result)";
}

// ---------------------------------------------------------------------------
// Scalar / structural ops
// ---------------------------------------------------------------------------

def Std_Expr : Std_Op<"std.expr", [Pure]> {
  // Legacy P1b compatibility only: opaque `sqlparser::ast::Expr` display text
  // in the `text` attribute.  P1c-2 lowering never emits this op; `ssa_to_plan`
  // still reads it so modules produced before the expression SSA landed remain
  // decodable.  TODO(P1c-3): delete once no P1b modules need reading.
  let arguments = (ins);
  let results = (outs AnyOf<Bool, Expr>:$result);
  let portability = "portable";
  let assemblyFormat = "attr-dict `:` type($result)";
}

// ---------------------------------------------------------------------------
// Expression ops (P1c-2)
//
// Operands/results are typed SSA values: `!expr` for scalar expressions and
// `!bool` for predicates.  Every op keeps the information needed to rebuild
// the exact `sqlparser::ast::Expr` (identifier quote styles, literal kind and
// text, operator text, cast data type, function name, ...); no op stores the
// display text of a whole subexpression.
// ---------------------------------------------------------------------------

def Std_Column : Std_Op<"std.column", [Pure]> {
  // `Identifier` / `CompoundIdentifier`.  Attributes:
  //   part.len, part.<i>.value, part.<i>.quote (optional)
  let arguments = (ins);
  let results = (outs AnyOf<Expr, Bool>:$result);
  let portability = "standard";
  let assemblyFormat = "attr-dict `:` type($result)";
}

def Std_Literal : Std_Op<"std.literal", [Pure]> {
  // Number/String/Boolean/Null/Placeholder.  Attributes:
  //   kind = number|string|bool|null|placeholder, value, long (number only)
  let arguments = (ins);
  let results = (outs AnyOf<Expr, Bool>:$result);
  let portability = "standard";
  let assemblyFormat = "attr-dict `:` type($result)";
}

def Std_Binary : Std_Op<"std.binary", [Pure]> {
  // Attributes: op = "+" | "-" | "*" | "/" | "%" | "||" | ">" | ">=" | "<" |
  // "<=" | "=" | "<>" | "AND" | "OR".
  let arguments = (ins AnyOf<Expr, Bool>:$lhs, AnyOf<Expr, Bool>:$rhs);
  let results = (outs AnyOf<Expr, Bool>:$result);
  let portability = "standard";
  let assemblyFormat = "$lhs `,` $rhs attr-dict `:` type($result)";
}

def Std_Unary : Std_Op<"std.unary", [Pure]> {
  // Attributes: op = "NOT" | "+" | "-".
  let arguments = (ins AnyOf<Expr, Bool>:$expr);
  let results = (outs AnyOf<Expr, Bool>:$result);
  let portability = "standard";
  let assemblyFormat = "$expr attr-dict `:` type($result)";
}

def Std_Cast : Std_Op<"std.cast", [Pure]> {
  // Attributes: kind = cast|try_cast|safe_cast|double_colon, data_type = the
  // dialect data-type text (e.g. "VARCHAR(10)").  Re-parsed fail-closed when
  // rebuilding the AST.
  let arguments = (ins AnyOf<Expr, Bool>:$expr);
  let results = (outs AnyOf<Expr, Bool>:$result);
  let portability = "standard";
  let assemblyFormat = "$expr attr-dict `:` type($result)";
}

def Std_Function : Std_Op<"std.function", [Pure]> {
  // Attributes: name parts (name.len/name.<i>.value/quote), args_style =
  // none|list, args_len, args.<i>.kind = expr|wildcard.
  let arguments = (ins Variadic<AnyOf<Expr, Bool>>:$args);
  let results = (outs AnyOf<Expr, Bool>:$result);
  let portability = "standard";
  let assemblyFormat = "$args attr-dict `:` type($result)";
}

def Std_Case : Std_Op<"std.case", [Pure]> {
  // Operand order: [operand?] (condition, result)* [else?].  Attributes:
  //   operand = bool, when_count = int, has_else = bool
  let arguments = (ins Variadic<AnyOf<Expr, Bool>>:$operands);
  let results = (outs AnyOf<Expr, Bool>:$result);
  let portability = "standard";
  let assemblyFormat = "$operands attr-dict `:` type($result)";
}

def Std_IsNull : Std_Op<"std.is_null", [Pure]> {
  // `expr IS [NOT] NULL`; attribute negated = bool.  True/False/Unknown
  // variants are unsupported (explicit error in lowering).
  let arguments = (ins AnyOf<Expr, Bool>:$expr);
  let results = (outs Bool:$result);
  let portability = "standard";
  let assemblyFormat = "$expr attr-dict `:` type($result)";
}

def Std_InList : Std_Op<"std.in_list", [Pure]> {
  // `expr [NOT] IN (list...)`; attribute negated = bool.  InSubquery/InUnnest
  // are unsupported in P1c-2.
  let arguments = (ins AnyOf<Expr, Bool>:$expr, Variadic<AnyOf<Expr, Bool>>:$list);
  let results = (outs Bool:$result);
  let portability = "standard";
  let assemblyFormat = "$expr `,` $list attr-dict `:` type($result)";
}

def Std_Between : Std_Op<"std.between", [Pure]> {
  // `expr [NOT] BETWEEN low AND high`; attribute negated = bool.
  let arguments = (ins AnyOf<Expr, Bool>:$expr, AnyOf<Expr, Bool>:$low, AnyOf<Expr, Bool>:$high);
  let results = (outs Bool:$result);
  let portability = "standard";
  let assemblyFormat = "$expr `,` $low `,` $high attr-dict `:` type($result)";
}

def Std_Like : Std_Op<"std.like", [Pure]> {
  // `expr [NOT] LIKE pattern [ESCAPE 'c']`; attributes negated/any = bool and
  // escape = the single-quoted escape character content (optional).
  // ILike/SimilarTo/RLike are unsupported in P1c-2.
  let arguments = (ins AnyOf<Expr, Bool>:$expr, AnyOf<Expr, Bool>:$pattern);
  let results = (outs Bool:$result);
  let portability = "standard";
  let assemblyFormat = "$expr `,` $pattern attr-dict `:` type($result)";
}

def Std_Nested : Std_Op<"std.nested", [Pure]> {
  // Parenthesized expression `(expr)`; preserves the `Expr::Nested` node.
  let arguments = (ins AnyOf<Expr, Bool>:$expr);
  let results = (outs AnyOf<Expr, Bool>:$result);
  let portability = "standard";
  let assemblyFormat = "$expr attr-dict `:` type($result)";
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
