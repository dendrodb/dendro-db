//! regen-caps: parse `capabilities/*.toml` and emit `src/caps_gen.rs` (a
//! committed artefact).
//!
//! Usage:
//!   cargo run -p dendro-ir --bin regen-caps                 # regenerate in place
//!   cargo run -p dendro-ir --bin regen-caps -- --check      # fail if stale (CI)
//!   cargo run -p dendro-ir --bin regen-caps -- --stdout     # print, do not write
//!   cargo run -p dendro-ir --bin regen-caps -- --caps-dir DIR --out FILE
//!
//! The TOML subset is deliberately tiny (see `capabilities/pg-16.toml`):
//! comments, one `[target.<id>]` section and `"<op>" = "<support>"` rows.
//! Anything else is rejected.  Schema checks:
//!   - target ids come from the fixed P4a set (unknown versions are rejected);
//!   - every capability key is a registered op (`ops/*.td`, via `lookup_op`);
//!   - support/loss/recipe spellings are known;
//!   - ops and targets are unique;
//!   - every target covers the mandatory baseline + representative ops.
//!
//! Determinism: targets and ops are emitted sorted, and the header embeds an
//! FNV-1a hash over every source file, so `--check` compares bytes exactly.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use dendro_ir::lookup_op;

type Result<T> = std::result::Result<T, String>;

const DEFAULT_CAPS_DIR: &str = "capabilities";
const DEFAULT_OUT: &str = "src/caps_gen.rs";
const FNV_OFFSET: u32 = 0x811c_9dc5;
const FNV_PRIME: u32 = 0x0100_0193;

/// P4a target matrix.  Adding a target/version is a deliberate generator
/// change, not a silent data edit.
const REQUIRED_TARGETS: [&str; 3] = ["pg-16", "mysql-8.0", "sqlite-3.50"];

/// Ops every target must have an explicit row for: the baseline relational
/// core (P4 spec item 4) plus the representative dialect/portable ops.
const REQUIRED_OPS: [&str; 19] = [
    "std.values",
    "std.scan",
    "std.filter",
    "std.project",
    "std.join",
    "std.aggregate",
    "std.distinct",
    "std.sort",
    "std.limit",
    "std.setop",
    "std.return",
    "std.expr",
    "std.upsert",
    "pg.distinct_on",
    "pg.returning",
    "mysql.on_duplicate_key_update",
    "mysql.index_hint",
    "mysql.optimizer_hint",
    "sqlite.indexed_by",
];

fn main() {
    if let Err(err) = run() {
        eprintln!("regen-caps: {err}");
        std::process::exit(1);
    }
}

struct Options {
    check: bool,
    stdout: bool,
    caps_dir: PathBuf,
    out: PathBuf,
}

fn run() -> Result<()> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut options = Options {
        check: false,
        stdout: false,
        caps_dir: manifest.join(DEFAULT_CAPS_DIR),
        out: manifest.join(DEFAULT_OUT),
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--check" => options.check = true,
            "--stdout" => options.stdout = true,
            "--caps-dir" => {
                let value = args.next().ok_or("--caps-dir requires a path")?;
                options.caps_dir = PathBuf::from(value);
            }
            "--out" => {
                let value = args.next().ok_or("--out requires a path")?;
                options.out = PathBuf::from(value);
            }
            "--help" | "-h" => {
                print_usage();
                return Ok(());
            }
            other => return Err(format!("unknown argument `{other}` (try --help)")),
        }
    }
    if options.check && options.stdout {
        return Err("--check and --stdout are mutually exclusive".to_string());
    }

    let sources = load_sources(&options.caps_dir)?;
    let targets = parse_targets(&sources)?;
    let generated = generate(&sources, &targets)?;

    if options.stdout {
        print!("{generated}");
        return Ok(());
    }
    if options.check {
        let current = match fs::read_to_string(&options.out) {
            Ok(current) => current,
            Err(err) => {
                return Err(format!(
                    "--check: cannot read {}: {err}; run `cargo run -p dendro-ir --bin regen-caps`",
                    options.out.display()
                ))
            }
        };
        if current != generated {
            return Err(format!(
                "{} is stale; run `cargo run -p dendro-ir --bin regen-caps`",
                options.out.display()
            ));
        }
        println!("regen-caps: {} is up to date", options.out.display());
        return Ok(());
    }

    fs::write(&options.out, &generated)
        .map_err(|err| format!("cannot write {}: {err}", options.out.display()))?;
    let (hash, _) = hash_sources(&sources);
    println!(
        "regen-caps: wrote {} ({} targets, source_hash 0x{hash:08x})",
        options.out.display(),
        targets.len()
    );
    Ok(())
}

fn print_usage() {
    println!(
        "regen-caps: generate crates/dendro-ir/src/caps_gen.rs from capabilities/*.toml\n\
         \n\
         Usage: regen-caps [--check | --stdout] [--caps-dir DIR] [--out FILE]\n\
         \n\
         --check      verify the committed output matches the capability tables\n\
         --stdout     print the generated Rust instead of writing it\n\
         --caps-dir   capability directory (default: <crate>/capabilities)\n\
         --out        output path (default: <crate>/src/caps_gen.rs)"
    );
}

// ---------------------------------------------------------------------------
// Sources and hashing
// ---------------------------------------------------------------------------

struct SourceFile {
    /// Stable label used in the generated header, e.g. `capabilities/pg-16.toml`.
    label: String,
    /// File stem, checked against the `[target.<id>]` section.
    stem: String,
    text: String,
}

fn load_sources(caps_dir: &Path) -> Result<Vec<SourceFile>> {
    let mut paths = Vec::new();
    let entries = fs::read_dir(caps_dir)
        .map_err(|err| format!("cannot read {}: {err}", caps_dir.display()))?;
    for entry in entries {
        let path = entry
            .map_err(|err| format!("cannot read {}: {err}", caps_dir.display()))?
            .path();
        if path.extension().is_some_and(|ext| ext == "toml") {
            paths.push(path);
        }
    }
    paths.sort();
    if paths.is_empty() {
        return Err(format!("no `.toml` files found in {}", caps_dir.display()));
    }
    let dir_label = caps_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(DEFAULT_CAPS_DIR);
    let mut sources = Vec::with_capacity(paths.len());
    for path in paths {
        let text = fs::read_to_string(&path)
            .map_err(|err| format!("cannot read {}: {err}", path.display()))?;
        let stem = path
            .file_stem()
            .and_then(|name| name.to_str())
            .ok_or_else(|| format!("non-UTF-8 file name: {}", path.display()))?
            .to_string();
        sources.push(SourceFile {
            label: format!("{dir_label}/{stem}.toml"),
            stem,
            text,
        });
    }
    Ok(sources)
}

fn fnv1a(hash: &mut u32, bytes: &[u8]) {
    for &byte in bytes {
        *hash ^= u32::from(byte);
        *hash = hash.wrapping_mul(FNV_PRIME);
    }
}

fn hash_text(text: &str) -> u32 {
    let mut hash = FNV_OFFSET;
    fnv1a(&mut hash, text.as_bytes());
    hash
}

fn hash_sources(sources: &[SourceFile]) -> (u32, Vec<(String, u32)>) {
    let mut combined = FNV_OFFSET;
    let mut per_file = Vec::with_capacity(sources.len());
    for source in sources {
        let file_hash = hash_text(&source.text);
        per_file.push((source.label.clone(), file_hash));
        fnv1a(&mut combined, source.label.as_bytes());
        fnv1a(&mut combined, &[0]);
        fnv1a(&mut combined, source.text.as_bytes());
        fnv1a(&mut combined, &[0xff]);
    }
    (combined, per_file)
}

// ---------------------------------------------------------------------------
// Restricted TOML subset
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LossKindDecl {
    MetadataOnly,
    PerformanceOnly,
    SemanticsChanged,
    DataLoss,
}

impl LossKindDecl {
    fn parse(text: &str) -> Result<Self> {
        match text {
            "metadata" => Ok(LossKindDecl::MetadataOnly),
            "performance" => Ok(LossKindDecl::PerformanceOnly),
            "semantics" => Ok(LossKindDecl::SemanticsChanged),
            "data" => Ok(LossKindDecl::DataLoss),
            other => Err(format!(
                "unknown loss `{other}` (expected metadata|performance|semantics|data)"
            )),
        }
    }

    fn variant(self) -> &'static str {
        match self {
            LossKindDecl::MetadataOnly => "MetadataOnly",
            LossKindDecl::PerformanceOnly => "PerformanceOnly",
            LossKindDecl::SemanticsChanged => "SemanticsChanged",
            LossKindDecl::DataLoss => "DataLoss",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum SupportDecl {
    Native,
    Exact(String),
    Lossy(String, LossKindDecl),
    Drop(LossKindDecl),
    Unsupported,
}

struct TargetDecl {
    dialect: String,
    version: String,
    /// `(op, support)` sorted at emit time; insertion order is not semantic.
    entries: Vec<(String, SupportDecl)>,
}

impl TargetDecl {
    fn id(&self) -> String {
        format!("{}-{}", self.dialect, self.version)
    }
}

fn strip_comment(line: &str) -> &str {
    // Neither op names nor recipes may contain `#`, so a plain split is safe
    // and much smaller than a quote-aware TOML scanner.
    match line.split_once('#') {
        Some((before, _)) => before,
        None => line,
    }
}

fn parse_quoted(text: &str) -> Result<&str> {
    let inner = text
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .ok_or_else(|| format!("expected a quoted string, got `{text}`"))?;
    if inner.is_empty() {
        return Err("empty quoted string".to_string());
    }
    if inner.contains('"') || inner.contains('\\') {
        return Err(format!(
            "unsupported quote/escape in `{text}` (the restricted subset has no escapes)"
        ));
    }
    if inner.chars().any(char::is_control) {
        return Err("control character in quoted string".to_string());
    }
    Ok(inner)
}

fn parse_recipe(recipe: &str) -> Result<()> {
    if recipe.is_empty() {
        return Err("empty lowering recipe".to_string());
    }
    let mut chars = recipe.chars();
    let first = chars.next().expect("non-empty");
    if !first.is_ascii_alphanumeric() {
        return Err(format!(
            "recipe `{recipe}` must start with an ASCII letter or digit"
        ));
    }
    if !chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '_') {
        return Err(format!(
            "recipe `{recipe}` may only contain ASCII letters, digits, `.` and `_`"
        ));
    }
    Ok(())
}

fn parse_support(value: &str) -> Result<SupportDecl> {
    match value {
        "native" => return Ok(SupportDecl::Native),
        "unsupported" => return Ok(SupportDecl::Unsupported),
        _ => {}
    }
    if let Some(recipe) = value.strip_prefix("exact:") {
        parse_recipe(recipe)?;
        return Ok(SupportDecl::Exact(recipe.to_string()));
    }
    if let Some(rest) = value.strip_prefix("lossy:") {
        let (recipe, loss) = rest
            .split_once(':')
            .ok_or_else(|| format!("`lossy:` needs `<recipe>:<loss>`, got `{value}`"))?;
        if loss.contains(':') {
            return Err(format!(
                "`lossy:` takes exactly one recipe and one loss, got `{value}`"
            ));
        }
        parse_recipe(recipe)?;
        return Ok(SupportDecl::Lossy(
            recipe.to_string(),
            LossKindDecl::parse(loss)?,
        ));
    }
    if let Some(loss) = value.strip_prefix("drop:") {
        return Ok(SupportDecl::Drop(LossKindDecl::parse(loss)?));
    }
    Err(format!(
        "unknown support `{value}` (expected native|unsupported|exact:<recipe>|\
         lossy:<recipe>:<loss>|drop:<loss>)"
    ))
}

fn parse_target_id(id: &str) -> Result<(String, String)> {
    let (dialect, version) = id
        .split_once('-')
        .ok_or_else(|| format!("target `{id}` must be `<dialect>-<version>`"))?;
    if !matches!(dialect, "pg" | "mysql" | "sqlite") {
        return Err(format!(
            "unknown target dialect `{dialect}` (known: pg, mysql, sqlite)"
        ));
    }
    if !REQUIRED_TARGETS.contains(&id) {
        return Err(format!(
            "unknown target `{id}` (P4a matrix: {})",
            REQUIRED_TARGETS.join(", ")
        ));
    }
    if version.is_empty()
        || version.starts_with('.')
        || version.ends_with('.')
        || version.contains("..")
        || !version.chars().all(|ch| ch.is_ascii_digit() || ch == '.')
    {
        return Err(format!("invalid version `{version}` in target `{id}`"));
    }
    Ok((dialect.to_string(), version.to_string()))
}

fn parse_source(source: &SourceFile) -> Result<TargetDecl> {
    let mut target: Option<TargetDecl> = None;
    let mut seen_ops: BTreeSet<String> = BTreeSet::new();
    for (index, raw) in source.text.lines().enumerate() {
        let line_no = index + 1;
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let err = |message: String| format!("{}:{line_no}: {message}", source.label);

        if let Some(rest) = line.strip_prefix('[') {
            if target.is_some() {
                return Err(err(
                    "multiple `[target.*]` sections in one file (one file = one target)"
                        .to_string(),
                ));
            }
            let inner = rest
                .strip_suffix(']')
                .ok_or_else(|| err(format!("unterminated section header `{line}`")))?;
            let id = inner.strip_prefix("target.").ok_or_else(|| {
                err(format!(
                    "only `[target.<id>]` sections are allowed, got `{inner}`"
                ))
            })?;
            let (dialect, version) = parse_target_id(id).map_err(err)?;
            if source.stem != id {
                return Err(err(format!(
                    "section targets `{id}` but the file is `{}.toml`",
                    source.stem
                )));
            }
            target = Some(TargetDecl {
                dialect,
                version,
                entries: Vec::new(),
            });
            continue;
        }

        let Some(current) = target.as_mut() else {
            return Err(err(
                "capability row appears before a `[target.<id>]` section".to_string(),
            ));
        };
        let (key_part, value_part) = line
            .split_once('=')
            .ok_or_else(|| err(format!("expected `\"<op>\" = \"<support>\"`, got `{line}`")))?;
        let op = parse_quoted(key_part.trim()).map_err(err)?;
        let support = parse_support(parse_quoted(value_part.trim()).map_err(err)?).map_err(err)?;
        let info = lookup_op(op).ok_or_else(|| {
            err(format!(
                "unknown op `{op}`; register it in ops/*.td and run `regen-ops` first"
            ))
        })?;
        // A `drop:` row is only meaningful for an op that explicitly declares
        // itself droppable; otherwise Silent legalization could delete a
        // semantic op by table mistake.
        if matches!(&support, SupportDecl::Drop(_)) && !info.is_droppable() {
            return Err(err(format!(
                "`drop:` requires the `Droppable` trait on `{op}`"
            )));
        }
        // Hints are metadata/performance by definition; a semantic loss cannot
        // be laundered through the hint path.
        if info.is_hint() {
            let semantic = match &support {
                SupportDecl::Drop(loss) | SupportDecl::Lossy(_, loss) => matches!(
                    loss,
                    LossKindDecl::SemanticsChanged | LossKindDecl::DataLoss
                ),
                _ => false,
            };
            if semantic {
                return Err(err(format!(
                    "hint op `{op}` cannot declare a semantic/data loss"
                )));
            }
        }
        if !seen_ops.insert(op.to_string()) {
            return Err(err(format!("duplicate capability row for `{op}`")));
        }
        current.entries.push((op.to_string(), support));
    }

    let target = target.ok_or_else(|| {
        format!(
            "{}: no `[target.<id>]` section (one file = one target)",
            source.label
        )
    })?;
    if target.entries.is_empty() {
        return Err(format!(
            "{}: target `{}` has no capability rows",
            source.label,
            target.id()
        ));
    }
    Ok(target)
}

fn parse_targets(sources: &[SourceFile]) -> Result<Vec<TargetDecl>> {
    let mut targets = Vec::with_capacity(sources.len());
    let mut seen = BTreeSet::new();
    for source in sources {
        let target = parse_source(source)?;
        if !seen.insert(target.id()) {
            return Err(format!(
                "{}: duplicate target `{}` (one file per target)",
                source.label,
                target.id()
            ));
        }
        targets.push(target);
    }
    targets.sort_by_key(|target| target.id());

    for required in REQUIRED_TARGETS {
        if !targets.iter().any(|target| target.id() == required) {
            return Err(format!(
                "missing required target `{required}` (P4a matrix: {})",
                REQUIRED_TARGETS.join(", ")
            ));
        }
    }
    for target in &targets {
        let present: BTreeSet<&str> = target.entries.iter().map(|(op, _)| op.as_str()).collect();
        for required in REQUIRED_OPS {
            if !present.contains(required) {
                return Err(format!(
                    "target `{}` is missing a capability row for `{required}`",
                    target.id()
                ));
            }
        }
    }
    Ok(targets)
}

// ---------------------------------------------------------------------------
// Emitter
// ---------------------------------------------------------------------------

fn generate(sources: &[SourceFile], targets: &[TargetDecl]) -> Result<String> {
    let (hash, per_file) = hash_sources(sources);
    let mut out = String::new();
    writeln!(
        out,
        "// @generated by `cargo run -p dendro-ir --bin regen-caps`; do not edit."
    )
    .expect("writing to String cannot fail");
    writeln!(out, "//").expect("writing to String cannot fail");
    writeln!(
        out,
        "// Source of truth: `crates/dendro-ir/capabilities/*.toml`.  Regenerate after"
    )
    .expect("writing to String cannot fail");
    writeln!(
        out,
        "// every capability change; `regen-caps --check` (run by the test suite) fails on drift."
    )
    .expect("writing to String cannot fail");
    writeln!(out, "//").expect("writing to String cannot fail");
    writeln!(out, "// source_hash: 0x{hash:08x}").expect("writing to String cannot fail");
    for (label, file_hash) in &per_file {
        writeln!(out, "//   {label}: 0x{file_hash:08x}").expect("writing to String cannot fail");
    }
    writeln!(out).expect("writing to String cannot fail");
    writeln!(
        out,
        "use crate::caps::{{Capability, LossKind, Support, TargetProfile}};"
    )
    .expect("writing to String cannot fail");
    writeln!(out).expect("writing to String cannot fail");
    writeln!(out, "pub const SOURCE_HASH: u32 = 0x{hash:08x};")
        .expect("writing to String cannot fail");
    writeln!(out).expect("writing to String cannot fail");
    writeln!(
        out,
        "// Layout is owned by the generator so `--check` can compare bytes exactly."
    )
    .expect("writing to String cannot fail");
    writeln!(out, "#[rustfmt::skip]").expect("writing to String cannot fail");
    writeln!(out, "pub static TARGETS: &[TargetProfile] = &[")
        .expect("writing to String cannot fail");

    for target in targets {
        writeln!(out, "    TargetProfile {{").expect("writing to String cannot fail");
        writeln!(out, "        dialect: {:?},", target.dialect)
            .expect("writing to String cannot fail");
        writeln!(out, "        version: {:?},", target.version)
            .expect("writing to String cannot fail");
        writeln!(out, "        caps: &[").expect("writing to String cannot fail");
        let mut entries: Vec<&(String, SupportDecl)> = target.entries.iter().collect();
        entries.sort_by(|left, right| left.0.cmp(&right.0));
        for (op, support) in entries {
            writeln!(
                out,
                "            Capability {{ op: {op:?}, support: {} }},",
                emit_support(support)
            )
            .expect("writing to String cannot fail");
        }
        writeln!(out, "        ],").expect("writing to String cannot fail");
        writeln!(out, "    }},").expect("writing to String cannot fail");
    }
    writeln!(out, "];").expect("writing to String cannot fail");
    Ok(out)
}

fn emit_support(support: &SupportDecl) -> String {
    match support {
        SupportDecl::Native => "Support::Native".to_string(),
        SupportDecl::Exact(recipe) => format!("Support::Exact({recipe:?})"),
        SupportDecl::Lossy(recipe, loss) => {
            format!("Support::Lossy({recipe:?}, LossKind::{})", loss.variant())
        }
        SupportDecl::Drop(loss) => format!("Support::Drop(LossKind::{})", loss.variant()),
        SupportDecl::Unsupported => "Support::Unsupported".to_string(),
    }
}
