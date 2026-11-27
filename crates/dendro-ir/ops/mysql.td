// Dendro IR `mysql` dialect op definitions (restricted TableGen-like DSL).
//
// Registered by `regen-ops`; capability data in `capabilities/mysql-8.0.toml`.
// P4a registers shapes only — target SQL emission is P4b.

def Mysql_OnDuplicateKeyUpdate : Std_Op<"mysql.on_duplicate_key_update", [Pure]> {
  // MySQL `INSERT ... ON DUPLICATE KEY UPDATE`.  The variadic expressions are
  // the assignment operands.  PG/SQLite legalize it to `std.upsert` only when
  // unique-key evidence exists (P4b analysis).
  let arguments = (ins AnyOf<Plan, Rel>:$input, Variadic<AnyOf<Expr, Bool>>:$exprs);
  let results = (outs AnyOf<Plan, Rel>:$result);
  let portability = "dialect:mysql";
  let assemblyFormat = "$input `,` $exprs attr-dict `:` type($result)";
}

def Mysql_IndexHint : Std_Op<"mysql.index_hint", [Pure, Hint, Droppable]> {
  // `USE/FORCE/IGNORE INDEX (...)`.  Never changes results, only the access
  // path; kept on the hint legalization path so it is preserved as a comment
  // (or translated) before ever being dropped.
  let arguments = (ins Optional<Any>:$input);
  let results = (outs Any:$result);
  let portability = "dialect:mysql";
  let assemblyFormat = "($input^)? attr-dict `:` type($result)";
}

def Mysql_OptimizerHint : Std_Op<"mysql.optimizer_hint", [Pure, Hint, Droppable]> {
  // `/*+ ... */` optimizer hint comment attached to a statement.
  let arguments = (ins Optional<Any>:$input);
  let results = (outs Any:$result);
  let portability = "dialect:mysql";
  let assemblyFormat = "($input^)? attr-dict `:` type($result)";
}
