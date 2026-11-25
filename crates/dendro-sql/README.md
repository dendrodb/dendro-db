# dendro-sql

`dendro-sql` is the standalone SQL frontend boundary described in
[`docs/REQ-sql-frontend-standalone.md`](../../docs/REQ-sql-frontend-standalone.md).
It is **IO-free and engine-free**: no object store, no WAL, no wire protocol,
no `dendro-core` dependency. The execution layer supplies schema/statistics
through host callbacks.

## What lives here (Phase 1)

| Module | Responsibility | Source |
|---|---|---|
| `dialect` | PG / MySQL / SQLite profiles, `?` → `$N` normalization | `dendro-core/src/sql/dialect.rs` (moved) |
| `parse` | `parse_batch`, `parse_only`, statement splitter, time-travel fallback | `dendro-core/src/sql/mod.rs` (extracted) |
| `plan` | logical plan IR, `build_plan`, `print_plan`, `rewrite_pushdown`, plan parser | `dendro-core/src/ir/plan.rs` (moved) |
| `canonical` | canonical plan form | `dendro-core/src/ir/canonical.rs` (moved) |
| `unparse` | plan → SQL and round-trip report | `dendro-core/src/ir/unparse.rs` (moved) |
| `optimize` | expression folding, conjunct split/classification, eq-copy / IN-list / filter-order rewrites | `dendro-core/src/sql/optimize.rs` (pure subset moved) |
| `privs` | pure table-reference walk (`required_privs`) | `dendro-core/src/sql/privs.rs` (extracted) |
| `policy` | mandatory row-predicate injection (REQ R4) | new |
| `access` | statement class (read-only / write / schema / txn / session / utility), connection access-mode gate (25006), replica-routing predicate; fail-closed, writable-CTE and nested-DML aware; `session_local` facts + `GatePolicy` knobs (temp-DDL: PG rejects, MySQL replica allows) | new (gateway mode) |
| `catalog` | Catalog IR (G1): `SqlType` (escape hatch `Other`, lossy-mapping aware), `ColumnDef`, value types (`ValueType` closed constraint algebra → `SlotRef` bindings → expanded CHECKs), `TableDef` with `Scope` + ext-field strategies, `MetaProvider` trait (epoch snapshots, `Result<Option<_>>` tri-state, batch) + `InMemoryCatalog` | new (REQ gateway mode) |
| `validate` | shadow semantic validation (G1 second half): name resolution + ambiguity detection against `MetaProvider` with scope-evidence FROM resolution, span-carrying diagnostics (Warning = known-schema issues, Info = undecidable: catalog miss / unknown sources / skipped nested scopes), catalog hit-rate stats; log-only, never fails | new (gateway mode) |
| `stmtir` | Statement IR (G1.5-lite): write/DDL facts in IR — write targets with scope-evidence triad (syntax `TEMPORARY`/`pg_temp.` → session registry → catalog), `Effects` (reads/writes/creates-temp/schema-mutation/locking/returns-rows), `Selection` (as_plan/apply_plan reversible WHERE lift), IR gate `check_ir_access` (25006) + `is_ir_read_only` routing; parity-tested against the AST gate on the G0 corpus (`tests/ir_gate_parity.rs`) | new (REQ gateway mode) |
| `scan` | pure scan/window/aggregate AST helpers | `dendro-core/src/sql/scan/*` (extracted) |
| `agg` | structural `AggCall` used by the plan IR | `dendro-core/src/sql/agg.rs` (extracted) |
| `text_util` | deterministic plan-text escaping | `dendro-core/src/ir/text.rs` (extracted helpers) |

`dendro-core` re-exports these modules, so its existing
`crate::sql::dialect::*`, `crate::ir::plan::*`, `crate::sql::optimize::*`
paths keep working. There is **one implementation**, not a fork.

## What deliberately stays in `dendro-core`

These still need storage/catalog callbacks and will move in Phase 2:

- `rewrite_stat_prop` and `rewrite_join_order` (statistics/catalog lookups);
- scalar text IR (`ir/text.rs` + `sql/scalar.rs`) because it depends on the
  execution value model;
- `inline_subqueries` (needs evaluated subquery values);
- `column_mask` (needs `TableSchema`);
- ACL enforcement and GRANT/REVOKE execution (policy, not parsing).

## Public API

```rust
use dendro_sql::{parse_batch, SqlDialect};
use dendro_sql::plan::{build_plan, print_plan, rewrite_pushdown};
use dendro_sql::policy::{inject_statement, RowPolicy};
use dendro_sql::privs::required_privs;

let stmts = parse_batch("SELECT id FROM orders WHERE total > 10", SqlDialect::Pg)?;
let mut q = ...;                         // Statement::Query
inject_statement(&mut q, &RowPolicy::eq("tenant_id", "acme"))?;
for (table, bits) in required_privs(&q) { /* audit / ACL */ }

// Gateway mode: connection access-mode gate + replica routing.
use dendro_sql::access::{check_access, check_access_policy, is_read_only, AccessMode, GatePolicy};
check_access(&stmts, AccessMode::ReadOnly)?;   // 25006 on any write (writable-CTE aware)
// MySQL read-replica semantics: allow CREATE TEMPORARY TABLE on a read-only conn.
check_access_policy(&stmts, AccessMode::ReadOnly, &GatePolicy::mysql_replica())?;
if is_read_only(&stmts) { /* route to replica pool */ }
```

The injected predicate is applied **before** the rewrite chains, so it is
pushed down exactly like a user predicate. See `policy.rs` tests for
SELECT/UNION/UPDATE/DELETE coverage.

## Tests

```bash
cargo test -p dendro-sql
cargo test -p dendro-core --lib
cargo test -p dendro-core --test parser_corpus --test plan_cache --test embed_api \
  --test optimizer_differential --test grant --test e2e -- --test-threads=1
```

`tests/golden/plans.ir` moved here with the plan printer; update it with
`UPDATE_GOLDEN=1` and review the diff (same discipline as before).

## Sync discipline

- One-way source of truth: move code here, then re-export from core; never
  copy a function into both crates.
- If a Phase-2 host callback is needed, add a trait to `host.rs` and adapt it
  in core; do not import `dendro-core` from this crate.
- License: Apache-2.0, same as dendro.
