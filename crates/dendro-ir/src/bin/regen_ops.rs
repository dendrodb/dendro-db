//! regen-ops: parse the restricted TableGen-like op definitions in `ops/*.td`
//! and emit `src/ops_gen.rs` (a committed artefact).
//!
//! Usage:
//!   cargo run -p dendro-ir --bin regen-ops                 # regenerate in place
//!   cargo run -p dendro-ir --bin regen-ops -- --check      # fail if stale (CI)
//!   cargo run -p dendro-ir --bin regen-ops -- --stdout     # print, do not write
//!   cargo run -p dendro-ir --bin regen-ops -- --ops-dir DIR --out FILE
//!
//! The DSL is intentionally smaller than TableGen: no inheritance, no
//! multiclass, no `let` overrides.  See `ops/std.td` for the grammar.
//! `assemblyFormat` is preserved verbatim; P1c does not generate parsers.
//!
//! Determinism: ops are emitted sorted by name and the generated header embeds
//! an FNV-1a hash over every source file, so same input always yields the same
//! bytes and `--check` detects drift between definitions and generated table.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, String>;

const DEFAULT_OPS_DIR: &str = "ops";
const DEFAULT_OUT: &str = "src/ops_gen.rs";
const FNV_OFFSET: u32 = 0x811c_9dc5;
const FNV_PRIME: u32 = 0x0100_0193;

fn main() {
    if let Err(err) = run() {
        eprintln!("regen-ops: {err}");
        std::process::exit(1);
    }
}

struct Options {
    check: bool,
    stdout: bool,
    ops_dir: PathBuf,
    out: PathBuf,
}

fn run() -> Result<()> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut options = Options {
        check: false,
        stdout: false,
        ops_dir: manifest.join(DEFAULT_OPS_DIR),
        out: manifest.join(DEFAULT_OUT),
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--check" => options.check = true,
            "--stdout" => options.stdout = true,
            "--ops-dir" => {
                let value = args.next().ok_or("--ops-dir requires a path")?;
                options.ops_dir = PathBuf::from(value);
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

    let sources = load_sources(&options.ops_dir)?;
    let registry = parse_registry(&sources)?;
    let generated = generate(&sources, &registry)?;

    if options.stdout {
        print!("{generated}");
        return Ok(());
    }
    if options.check {
        let current = match fs::read_to_string(&options.out) {
            Ok(current) => current,
            Err(err) => {
                return Err(format!(
                    "--check: cannot read {}: {err}; run `cargo run -p dendro-ir --bin regen-ops`",
                    options.out.display()
                ))
            }
        };
        if current != generated {
            return Err(format!(
                "{} is stale; run `cargo run -p dendro-ir --bin regen-ops`",
                options.out.display()
            ));
        }
        println!("regen-ops: {} is up to date", options.out.display());
        return Ok(());
    }

    fs::write(&options.out, &generated)
        .map_err(|err| format!("cannot write {}: {err}", options.out.display()))?;
    let (hash, _) = hash_sources(&sources);
    println!(
        "regen-ops: wrote {} ({} ops, source_hash 0x{hash:08x})",
        options.out.display(),
        registry.ops.len()
    );
    Ok(())
}

fn print_usage() {
    println!(
        "regen-ops: generate crates/dendro-ir/src/ops_gen.rs from ops/*.td\n\
         \n\
         Usage: regen-ops [--check | --stdout] [--ops-dir DIR] [--out FILE]\n\
         \n\
         --check      verify the committed output matches the definitions\n\
         --stdout     print the generated Rust instead of writing it\n\
         --ops-dir    definitions directory (default: <crate>/ops)\n\
         --out        output path (default: <crate>/src/ops_gen.rs)"
    );
}

// ---------------------------------------------------------------------------
// Sources and hashing
// ---------------------------------------------------------------------------

struct SourceFile {
    /// Stable label used in the generated header, e.g. `ops/std.td`.
    label: String,
    text: String,
}

fn load_sources(ops_dir: &Path) -> Result<Vec<SourceFile>> {
    let mut paths = Vec::new();
    let entries =
        fs::read_dir(ops_dir).map_err(|err| format!("cannot read {}: {err}", ops_dir.display()))?;
    for entry in entries {
        let path = entry
            .map_err(|err| format!("cannot read {}: {err}", ops_dir.display()))?
            .path();
        if path.extension().is_some_and(|ext| ext == "td") {
            paths.push(path);
        }
    }
    paths.sort();
    if paths.is_empty() {
        return Err(format!("no `.td` files found in {}", ops_dir.display()));
    }
    let dir_label = ops_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(DEFAULT_OPS_DIR);
    let mut sources = Vec::with_capacity(paths.len());
    for path in paths {
        let text = fs::read_to_string(&path)
            .map_err(|err| format!("cannot read {}: {err}", path.display()))?;
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| format!("non-UTF-8 file name: {}", path.display()))?;
        sources.push(SourceFile {
            label: format!("{dir_label}/{name}"),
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
// Lexer
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
enum Tok {
    Ident(String),
    Str(String),
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Lt,
    Gt,
    Colon,
    Semi,
    Comma,
    Eq,
    Dollar,
}

fn lex(src: &str) -> Result<Vec<Tok>> {
    let bytes = src.as_bytes();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        match byte {
            b' ' | b'\t' | b'\r' | b'\n' => i += 1,
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'"' => {
                i += 1;
                let mut text = String::new();
                let mut closed = false;
                while i < bytes.len() {
                    match bytes[i] {
                        b'"' => {
                            i += 1;
                            closed = true;
                            break;
                        }
                        b'\\' => {
                            i += 1;
                            match bytes.get(i) {
                                Some(b'"') => {
                                    text.push('"');
                                    i += 1;
                                }
                                Some(b'\\') => {
                                    text.push('\\');
                                    i += 1;
                                }
                                Some(b'n') => {
                                    text.push('\n');
                                    i += 1;
                                }
                                Some(b't') => {
                                    text.push('\t');
                                    i += 1;
                                }
                                _ => return Err("unterminated escape in string".to_string()),
                            }
                        }
                        _ => {
                            let ch = src[i..]
                                .chars()
                                .next()
                                .ok_or_else(|| "invalid UTF-8 in string".to_string())?;
                            text.push(ch);
                            i += ch.len_utf8();
                        }
                    }
                }
                if !closed {
                    return Err("unterminated string literal".to_string());
                }
                toks.push(Tok::Str(text));
            }
            _ if byte.is_ascii_alphabetic() || byte == b'_' => {
                let start = i;
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
                {
                    i += 1;
                }
                toks.push(Tok::Ident(src[start..i].to_string()));
            }
            _ => {
                let tok = match byte {
                    b'(' => Tok::LParen,
                    b')' => Tok::RParen,
                    b'{' => Tok::LBrace,
                    b'}' => Tok::RBrace,
                    b'[' => Tok::LBracket,
                    b']' => Tok::RBracket,
                    b'<' => Tok::Lt,
                    b'>' => Tok::Gt,
                    b':' => Tok::Colon,
                    b';' => Tok::Semi,
                    b',' => Tok::Comma,
                    b'=' => Tok::Eq,
                    b'$' => Tok::Dollar,
                    _ => {
                        let ch = src[i..].chars().next().unwrap_or('?');
                        return Err(format!("unexpected character `{ch}` at byte {i}"));
                    }
                };
                i += 1;
                toks.push(tok);
            }
        }
    }
    Ok(toks)
}

// ---------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------

struct TypeDecl {
    ident: String,
    key: String,
}

struct PortDecl {
    name: String,
    constraint: ConstraintExpr,
    variadic: bool,
    optional: bool,
}

enum ConstraintExpr {
    Atom(String),
    AnyOf(Vec<String>),
}

struct OpDecl {
    ident: String,
    name: String,
    traits: Vec<String>,
    arguments: Vec<PortDecl>,
    results: Vec<PortDecl>,
    portability: String,
    assembly_format: String,
}

struct Registry {
    /// DSL type ident -> constraint key (`plan`, `rel`, `bool`, ...).
    type_keys: BTreeMap<String, String>,
    ops: Vec<OpDecl>,
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn new(toks: Vec<Tok>) -> Self {
        Self { toks, pos: 0 }
    }

    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn bump(&mut self) -> Option<Tok> {
        let tok = self.toks.get(self.pos).cloned();
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn expect(&mut self, expected: Tok) -> Result<()> {
        match self.bump() {
            Some(actual) if actual == expected => Ok(()),
            Some(actual) => Err(format!("expected {expected:?}, got {actual:?}")),
            None => Err(format!("expected {expected:?}, got end of file")),
        }
    }

    fn expect_ident(&mut self) -> Result<String> {
        match self.bump() {
            Some(Tok::Ident(ident)) => Ok(ident),
            Some(other) => Err(format!("expected identifier, got {other:?}")),
            None => Err("expected identifier, got end of file".to_string()),
        }
    }

    fn expect_ident_value(&mut self, value: &str) -> Result<()> {
        let ident = self.expect_ident()?;
        if ident == value {
            Ok(())
        } else {
            Err(format!("expected `{value}`, got `{ident}`"))
        }
    }

    fn expect_str(&mut self) -> Result<String> {
        match self.bump() {
            Some(Tok::Str(text)) => Ok(text),
            Some(other) => Err(format!("expected string literal, got {other:?}")),
            None => Err("expected string literal, got end of file".to_string()),
        }
    }

    fn parse_file(&mut self) -> Result<(Vec<TypeDecl>, Vec<OpDecl>)> {
        let mut types = Vec::new();
        let mut ops = Vec::new();
        while self.peek().is_some() {
            self.expect_ident_value("def")?;
            let ident = self.expect_ident()?;
            self.expect(Tok::Colon)?;
            let class = self.expect_ident()?;
            self.expect(Tok::Lt)?;
            match class.as_str() {
                "Std_Type" => {
                    let key = self.expect_str()?;
                    self.expect(Tok::Gt)?;
                    self.expect(Tok::Semi)?;
                    types.push(TypeDecl { ident, key });
                }
                "Std_Op" => {
                    let name = self.expect_str()?;
                    self.expect(Tok::Comma)?;
                    self.expect(Tok::LBracket)?;
                    let mut traits = Vec::new();
                    while self.peek() != Some(&Tok::RBracket) {
                        traits.push(self.expect_ident()?);
                        if self.peek() == Some(&Tok::Comma) {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    self.expect(Tok::RBracket)?;
                    self.expect(Tok::Gt)?;
                    let (arguments, results, portability, assembly_format) = self.parse_body()?;
                    ops.push(OpDecl {
                        ident,
                        name,
                        traits,
                        arguments,
                        results,
                        portability,
                        assembly_format,
                    });
                }
                other => {
                    return Err(format!(
                        "unknown definition class `{other}`: expected Std_Type or Std_Op"
                    ))
                }
            }
        }
        Ok((types, ops))
    }

    fn parse_body(&mut self) -> Result<(Vec<PortDecl>, Vec<PortDecl>, String, String)> {
        self.expect(Tok::LBrace)?;
        let mut arguments = None;
        let mut results = None;
        let mut portability = None;
        let mut assembly_format = None;
        while self.peek() != Some(&Tok::RBrace) {
            if self.peek().is_none() {
                return Err("unexpected end of file in op body".to_string());
            }
            self.expect_ident_value("let")?;
            let field = self.expect_ident()?;
            self.expect(Tok::Eq)?;
            match field.as_str() {
                "arguments" => arguments = Some(self.parse_ports("ins")?),
                "results" => results = Some(self.parse_ports("outs")?),
                "portability" => portability = Some(self.expect_str()?),
                "assemblyFormat" => assembly_format = Some(self.expect_str()?),
                other => return Err(format!("unknown op field `{other}`")),
            }
            self.expect(Tok::Semi)?;
        }
        self.expect(Tok::RBrace)?;
        Ok((
            arguments.ok_or("missing `let arguments`")?,
            results.ok_or("missing `let results`")?,
            portability.ok_or("missing `let portability`")?,
            assembly_format.ok_or("missing `let assemblyFormat`")?,
        ))
    }

    fn parse_ports(&mut self, direction: &str) -> Result<Vec<PortDecl>> {
        self.expect(Tok::LParen)?;
        self.expect_ident_value(direction)?;
        let mut ports = Vec::new();
        while self.peek() != Some(&Tok::RParen) {
            ports.push(self.parse_port()?);
            if self.peek() == Some(&Tok::Comma) {
                self.bump();
            } else {
                break;
            }
        }
        self.expect(Tok::RParen)?;
        Ok(ports)
    }

    fn parse_port(&mut self) -> Result<PortDecl> {
        let mut optional = false;
        let mut variadic = false;
        let wrapper = match self.peek() {
            Some(Tok::Ident(ident)) => Some(ident.clone()),
            _ => None,
        };
        match wrapper.as_deref() {
            Some("Optional") => {
                optional = true;
                self.bump();
                self.expect(Tok::Lt)?;
            }
            Some("Variadic") => {
                variadic = true;
                self.bump();
                self.expect(Tok::Lt)?;
            }
            _ => {}
        }

        let constraint = if matches!(self.peek(), Some(Tok::Ident(ident)) if ident == "AnyOf") {
            self.bump();
            self.expect(Tok::Lt)?;
            let mut alternatives = vec![self.expect_ident()?];
            while self.peek() == Some(&Tok::Comma) {
                self.bump();
                alternatives.push(self.expect_ident()?);
            }
            self.expect(Tok::Gt)?;
            ConstraintExpr::AnyOf(alternatives)
        } else {
            ConstraintExpr::Atom(self.expect_ident()?)
        };

        if optional || variadic {
            self.expect(Tok::Gt)?;
        }
        self.expect(Tok::Colon)?;
        self.expect(Tok::Dollar)?;
        let name = self.expect_ident()?;
        Ok(PortDecl {
            name,
            constraint,
            variadic,
            optional,
        })
    }
}

fn parse_registry(sources: &[SourceFile]) -> Result<Registry> {
    let mut type_keys = BTreeMap::new();
    let mut ops = Vec::new();
    for source in sources {
        let toks = lex(&source.text).map_err(|err| format!("{}: {err}", source.label))?;
        let mut parser = Parser::new(toks);
        let (types, file_ops) = parser
            .parse_file()
            .map_err(|err| format!("{}: {err}", source.label))?;
        for decl in types {
            if type_keys
                .insert(decl.ident.clone(), decl.key.clone())
                .is_some()
            {
                return Err(format!(
                    "{}: duplicate type definition `{}`",
                    source.label, decl.ident
                ));
            }
        }
        for op in file_ops {
            if ops
                .iter()
                .any(|existing: &OpDecl| existing.ident == op.ident)
            {
                return Err(format!(
                    "{}: duplicate op definition `{}`",
                    source.label, op.ident
                ));
            }
            ops.push(op);
        }
    }
    validate_types(&type_keys)?;
    validate_ops(&ops, &type_keys)?;
    Ok(Registry { type_keys, ops })
}

const TYPE_KEYS: [&str; 7] = ["any", "bool", "expr", "plan", "rel", "table", "token"];
const TRAITS: [&str; 7] = [
    "Pure",
    "Effectful",
    "Terminator",
    "Region",
    "Symbol",
    "Hint",
    "Droppable",
];
const NAMESPACES: [&str; 4] = ["std", "pg", "mysql", "sqlite"];

fn validate_types(type_keys: &BTreeMap<String, String>) -> Result<()> {
    if type_keys.is_empty() {
        return Err("no constraint declarations (`Std_Type`) found".to_string());
    }
    for (ident, key) in type_keys {
        if !TYPE_KEYS.contains(&key.as_str()) {
            return Err(format!(
                "type `{ident}` uses unknown constraint key `{key}` (known: {})",
                TYPE_KEYS.join(", ")
            ));
        }
    }
    Ok(())
}

fn validate_ops(ops: &[OpDecl], type_keys: &BTreeMap<String, String>) -> Result<()> {
    if ops.is_empty() {
        return Err("no op definitions (`Std_Op`) found".to_string());
    }
    let mut names = BTreeSet::new();
    for op in ops {
        validate_op_name(&op.name)?;
        if !names.insert(op.name.clone()) {
            return Err(format!("duplicate op name `{}`", op.name));
        }
        if op.assembly_format.is_empty() {
            return Err(format!("op `{}`: empty assemblyFormat", op.name));
        }
        validate_portability(&op.portability).map_err(|err| format!("op `{}`: {err}", op.name))?;
        for trait_ in &op.traits {
            if !TRAITS.contains(&trait_.as_str()) {
                return Err(format!(
                    "op `{}`: unknown trait `{trait_}` (known: {})",
                    op.name,
                    TRAITS.join(", ")
                ));
            }
        }
        if op.traits.iter().any(|t| t == "Pure") && op.traits.iter().any(|t| t == "Effectful") {
            return Err(format!(
                "op `{}`: traits Pure and Effectful are mutually exclusive",
                op.name
            ));
        }
        validate_ports(&op.name, "operands", &op.arguments, type_keys)?;
        validate_ports(&op.name, "results", &op.results, type_keys)?;
    }
    Ok(())
}

fn validate_op_name(name: &str) -> Result<()> {
    let Some((namespace, mnemonic)) = name.split_once('.') else {
        return Err(format!("op name `{name}` must be `<namespace>.<mnemonic>`"));
    };
    if !NAMESPACES.contains(&namespace) {
        return Err(format!(
            "op name `{name}`: unknown namespace `{namespace}` (known: {})",
            NAMESPACES.join(", ")
        ));
    }
    let valid = !mnemonic.is_empty()
        && mnemonic
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic())
        && mnemonic
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_');
    if !valid {
        return Err(format!(
            "op name `{name}`: mnemonic must be lowercase ASCII letters, digits or `_`"
        ));
    }
    Ok(())
}

fn validate_portability(value: &str) -> Result<()> {
    if let Some(dialect) = value.strip_prefix("dialect:") {
        if dialect != "pg" && dialect != "mysql" && dialect != "sqlite" {
            return Err(format!(
                "unknown dialect `{dialect}` in portability `{value}`"
            ));
        }
        return Ok(());
    }
    match value {
        "standard" | "portable" | "internal" => Ok(()),
        other => Err(format!(
            "unknown portability `{other}` (expected standard|portable|internal|dialect:<id>)"
        )),
    }
}

fn validate_ports(
    op_name: &str,
    direction: &str,
    ports: &[PortDecl],
    type_keys: &BTreeMap<String, String>,
) -> Result<()> {
    let mut names = BTreeSet::new();
    let mut saw_variadic = false;
    for port in ports {
        if !names.insert(port.name.clone()) {
            return Err(format!(
                "op `{op_name}`: duplicate {direction} name `{}`",
                port.name
            ));
        }
        if port.optional && port.variadic {
            return Err(format!(
                "op `{op_name}`: {direction} `{}` cannot be both Optional and Variadic",
                port.name
            ));
        }
        if saw_variadic {
            return Err(format!(
                "op `{op_name}`: {direction} `{}` follows a Variadic port; variadic must be last",
                port.name
            ));
        }
        saw_variadic = port.variadic;
        match &port.constraint {
            ConstraintExpr::Atom(ident) => {
                if !type_keys.contains_key(ident) {
                    return Err(format!(
                        "op `{op_name}`: {direction} `{}` references undeclared constraint `{ident}`",
                        port.name
                    ));
                }
            }
            ConstraintExpr::AnyOf(alternatives) => {
                if alternatives.len() < 2 {
                    return Err(format!(
                        "op `{op_name}`: {direction} `{}`: AnyOf needs at least two alternatives",
                        port.name
                    ));
                }
                for ident in alternatives {
                    if !type_keys.contains_key(ident) {
                        return Err(format!(
                            "op `{op_name}`: {direction} `{}` references undeclared constraint `{ident}`",
                            port.name
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Emitter
// ---------------------------------------------------------------------------

fn generate(sources: &[SourceFile], registry: &Registry) -> Result<String> {
    let (hash, per_file) = hash_sources(sources);
    let mut out = String::new();
    writeln!(
        out,
        "// @generated by `cargo run -p dendro-ir --bin regen-ops`; do not edit."
    )
    .expect("writing to String cannot fail");
    writeln!(out, "//").expect("writing to String cannot fail");
    writeln!(
        out,
        "// Source of truth: `crates/dendro-ir/ops/*.td`.  Regenerate after every"
    )
    .expect("writing to String cannot fail");
    writeln!(
        out,
        "// definition change; `regen-ops --check` (run by the test suite) fails on drift."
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
        "use crate::ops::{{Constraint, OpInfo, Port, Portability, Trait}};"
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
    writeln!(out, "pub static OPS: &[OpInfo] = &[").expect("writing to String cannot fail");

    let mut ops: Vec<&OpDecl> = registry.ops.iter().collect();
    ops.sort_by(|left, right| left.name.cmp(&right.name));
    for op in ops {
        writeln!(out, "    OpInfo {{").expect("writing to String cannot fail");
        writeln!(out, "        name: {:?},", op.name).expect("writing to String cannot fail");
        emit_ports(&mut out, "operands", &op.arguments, &registry.type_keys)?;
        emit_ports(&mut out, "results", &op.results, &registry.type_keys)?;
        emit_traits(&mut out, &op.traits)?;
        writeln!(
            out,
            "        portability: {},",
            emit_portability(&op.portability)?
        )
        .expect("writing to String cannot fail");
        writeln!(out, "        assembly_format: {:?},", op.assembly_format)
            .expect("writing to String cannot fail");
        writeln!(out, "    }},").expect("writing to String cannot fail");
    }
    writeln!(out, "];").expect("writing to String cannot fail");
    Ok(out)
}

fn emit_ports(
    out: &mut String,
    field: &str,
    ports: &[PortDecl],
    type_keys: &BTreeMap<String, String>,
) -> Result<()> {
    if ports.is_empty() {
        writeln!(out, "        {field}: &[],").expect("writing to String cannot fail");
        return Ok(());
    }
    writeln!(out, "        {field}: &[").expect("writing to String cannot fail");
    for port in ports {
        writeln!(
            out,
            "            Port {{ name: {:?}, constraint: {}, variadic: {}, optional: {} }},",
            port.name,
            emit_constraint(&port.constraint, type_keys)?,
            port.variadic,
            port.optional
        )
        .expect("writing to String cannot fail");
    }
    writeln!(out, "        ],").expect("writing to String cannot fail");
    Ok(())
}

fn emit_constraint(
    constraint: &ConstraintExpr,
    type_keys: &BTreeMap<String, String>,
) -> Result<String> {
    match constraint {
        ConstraintExpr::Atom(ident) => Ok(format!(
            "Constraint::{}",
            constraint_variant(ident, type_keys)?
        )),
        ConstraintExpr::AnyOf(alternatives) => {
            let mut variants = Vec::with_capacity(alternatives.len());
            for ident in alternatives {
                variants.push(format!(
                    "Constraint::{}",
                    constraint_variant(ident, type_keys)?
                ));
            }
            Ok(format!("Constraint::AnyOf(&[{}])", variants.join(", ")))
        }
    }
}

fn constraint_variant(ident: &str, type_keys: &BTreeMap<String, String>) -> Result<&'static str> {
    let key = type_keys
        .get(ident)
        .ok_or_else(|| format!("undeclared constraint `{ident}`"))?;
    match key.as_str() {
        "any" => Ok("Any"),
        "plan" => Ok("Plan"),
        "rel" => Ok("Rel"),
        "bool" => Ok("Bool"),
        "expr" => Ok("Expr"),
        "table" => Ok("Table"),
        "token" => Ok("Token"),
        other => Err(format!("unsupported constraint key `{other}`")),
    }
}

fn emit_traits(out: &mut String, traits: &[String]) -> Result<()> {
    if traits.is_empty() {
        writeln!(out, "        traits: &[],").expect("writing to String cannot fail");
        return Ok(());
    }
    let mut variants = Vec::with_capacity(traits.len());
    for trait_ in traits {
        if !TRAITS.contains(&trait_.as_str()) {
            return Err(format!("unknown trait `{trait_}`"));
        }
        variants.push(format!("Trait::{trait_}"));
    }
    writeln!(out, "        traits: &[{}],", variants.join(", "))
        .expect("writing to String cannot fail");
    Ok(())
}

fn emit_portability(value: &str) -> Result<String> {
    if let Some(dialect) = value.strip_prefix("dialect:") {
        validate_portability(value)?;
        return Ok(format!("Portability::Dialect({dialect:?})"));
    }
    match value {
        "standard" => Ok("Portability::Standard".to_string()),
        "portable" => Ok("Portability::Portable".to_string()),
        "internal" => Ok("Portability::Internal".to_string()),
        other => Err(format!("unknown portability `{other}`")),
    }
}
