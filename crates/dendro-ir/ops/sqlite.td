// Dendro IR `sqlite` dialect op definitions (restricted TableGen-like DSL).
//
// Registered by `regen-ops`; capability data in `capabilities/sqlite-3.50.toml`.
// P4a registers shapes only — target SQL emission is P4b.

def Sqlite_IndexedBy : Std_Op<"sqlite.indexed_by", [Pure, Hint, Droppable]> {
  // `INDEXED BY <index>` / `NOT INDEXED`.  It pins the access path and cannot
  // change results; PG/MySQL drop it only through the hint path
  // (`PreserveAsComment` by default), never as a silent semantic change.
  let arguments = (ins Optional<Any>:$input);
  let results = (outs Any:$result);
  let portability = "dialect:sqlite";
  let assemblyFormat = "($input^)? attr-dict `:` type($result)";
}
