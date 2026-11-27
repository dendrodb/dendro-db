// Dendro IR `pg` dialect op definitions (restricted TableGen-like DSL).
//
// These ops are registered like `std` ops and validated by the same
// `regen-ops` pipeline; capability data for them lives in
// `capabilities/pg-16.toml`.  P4a registers the shapes only — target SQL
// emission is P4b.
//
// See `ops/std.td` for the grammar.  One `.td` file per dialect keeps
// `regen-ops --check` diagnostics attributable to the right dialect.

def Pg_DistinctOn : Std_Op<"pg.distinct_on", [Pure]> {
  // `SELECT DISTINCT ON (keys...) ... ORDER BY ...`.  The `input` relation is
  // followed by the key expressions and (implementation-defined) trailing
  // order expressions; the split is carried in `keys_len`.
  let arguments = (ins AnyOf<Plan, Rel>:$input, Variadic<AnyOf<Expr, Bool>>:$exprs);
  let results = (outs AnyOf<Plan, Rel>:$result);
  let portability = "dialect:pg";
  let assemblyFormat = "$input `,` $exprs attr-dict `:` type($result)";
}

def Pg_Returning : Std_Op<"pg.returning", [Pure]> {
  // PostgreSQL `RETURNING` envelope on DML.  `input` is the effect token /
  // relation produced by the DML and the variadic expressions are the returned
  // columns.  MySQL 8.0 has no equivalent, so legalization must reject it
  // rather than fabricate a separate SELECT (DESIGN-ir-v2-ssa §6.4).
  let arguments = (ins Any:$input, Variadic<AnyOf<Expr, Bool>>:$exprs);
  let results = (outs Any:$result);
  let portability = "dialect:pg";
  let assemblyFormat = "$input `,` $exprs attr-dict `:` type($result)";
}
