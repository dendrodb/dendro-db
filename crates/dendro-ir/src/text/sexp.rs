//! S-expression canonical text form (stable, machine-friendly).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::model::{Attr, BlockId, ColumnType, Module, RelType, Type, ValueId};
use crate::text::lex::{escape_string, lex, Tok};

pub fn print(module: &Module) -> String {
    let mut out = String::new();
    out.push_str("(module\n");
    for func in &module.functions {
        let _ = write!(out, "  (func @{} (args", func.name);
        for &arg in &func.args {
            let _ = write!(
                out,
                " (%{} {})",
                arg.0,
                print_type(&module.values[arg.0 as usize].ty)
            );
        }
        let _ = writeln!(out, ") (result {})", print_type(&func.result));
        out.push_str("    (block\n");
        let region = &module.regions[func.body.0 as usize];
        for &block_id in &region.blocks {
            let block = &module.blocks[block_id.0 as usize];
            for &op_id in &block.ops {
                let op = &module.ops[op_id.0 as usize];
                if op.name == "std.return" {
                    out.push_str("      (return");
                    for &operand in &op.operands {
                        let _ = write!(out, " %{}", operand.0);
                    }
                    out.push_str(")\n");
                    continue;
                }
                let _ = write!(out, "      (op {} (", op.name);
                for (i, &operand) in op.operands.iter().enumerate() {
                    if i > 0 {
                        out.push(' ');
                    }
                    let _ = write!(out, "%{}", operand.0);
                }
                out.push_str(") (result");
                for &result in &op.results {
                    let _ = write!(
                        out,
                        " %{} {}",
                        result.0,
                        print_type(&module.values[result.0 as usize].ty)
                    );
                }
                out.push(')');
                if !op.attrs.is_empty() {
                    out.push_str(" (attrs");
                    for (k, v) in &op.attrs {
                        let _ = write!(out, " ({k} {})", print_attr(v));
                    }
                    out.push(')');
                }
                out.push_str(")\n");
            }
        }
        out.push_str("    ))\n");
    }
    out.push_str(")\n");
    out
}

pub fn print_type(ty: &Type) -> String {
    match ty {
        Type::I64 => "(i64)".into(),
        Type::I32 => "(i32)".into(),
        Type::Bool => "(bool)".into(),
        Type::Text => "(text)".into(),
        Type::Token => "(token)".into(),
        Type::Other(raw) => format!("(other {raw})"),
        Type::Decimal { precision, scale } => match (precision, scale) {
            (Some(p), Some(s)) => format!("(decimal {p} {s})"),
            (Some(p), None) => format!("(decimal {p})"),
            _ => "(decimal)".into(),
        },
        Type::Table(name) => format!("(table {name})"),
        Type::Col(inner) => format!("(col {})", print_type(inner)),
        Type::Tuple(items) => {
            let items = items.iter().map(print_type).collect::<Vec<_>>().join(" ");
            format!("(tuple {items})")
        }
        Type::Rel(rel) => {
            let cols = rel
                .columns
                .iter()
                .map(|c| {
                    let nullable = if c.nullable { " ?" } else { "" };
                    format!("({} {}{nullable})", c.name, print_type(&c.ty))
                })
                .collect::<Vec<_>>()
                .join(" ");
            format!("(rel {cols})")
        }
    }
}

fn print_attr(attr: &Attr) -> String {
    match attr {
        Attr::Str(s) => escape_string(s),
        Attr::Int(n) => n.to_string(),
        Attr::Bool(b) => b.to_string(),
    }
}

// ---------------------------------------------------------------------------
// Parser: generic S-expression tree first, then structural lowering.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Node {
    List(Vec<Node>),
    Atom(String),
    Str(String),
    Int(i64),
    Value(u32),
}

pub fn parse(src: &str) -> Result<Module, String> {
    let toks = lex(src)?;
    let mut p = NodeParser { toks, pos: 0 };
    let node = p.parse_node()?.ok_or("empty S-expression")?;
    let Node::List(items) = &node else {
        return Err("module must be a list".into());
    };
    if atom(items.first()) != Some("module") {
        return Err("expected (module ...)".into());
    }
    let mut module = Module::new();
    for item in &items[1..] {
        let Node::List(func) = item else {
            return Err("module child must be a list".into());
        };
        if atom(func.first()) == Some("func") {
            parse_func(&mut module, func)?;
        } else {
            return Err(format!("unknown module child {:?}", func.first()));
        }
    }
    Ok(module)
}

struct NodeParser {
    toks: Vec<Tok>,
    pos: usize,
}

impl NodeParser {
    fn next(&mut self) -> Option<Tok> {
        while matches!(self.toks.get(self.pos), Some(Tok::Newline)) {
            self.pos += 1;
        }
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_node(&mut self) -> Result<Option<Node>, String> {
        let Some(tok) = self.next() else {
            return Ok(None);
        };
        match tok {
            Tok::LParen => {
                let mut items = Vec::new();
                loop {
                    while matches!(self.toks.get(self.pos), Some(Tok::Newline)) {
                        self.pos += 1;
                    }
                    if matches!(self.toks.get(self.pos), Some(Tok::RParen)) {
                        self.pos += 1;
                        break;
                    }
                    match self.parse_node()? {
                        Some(node) => items.push(node),
                        None => return Err("unterminated list".into()),
                    }
                }
                Ok(Some(Node::List(items)))
            }
            Tok::RParen => Err("unexpected ')'".into()),
            Tok::At => {
                let Some(Tok::Ident(name)) = self.next() else {
                    return Err("expected name after '@'".into());
                };
                Ok(Some(Node::Atom(format!("@{name}"))))
            }
            Tok::Ident(s) => Ok(Some(Node::Atom(s))),
            Tok::Str(s) => Ok(Some(Node::Str(s))),
            Tok::Int(n) => Ok(Some(Node::Int(n))),
            Tok::Percent(n) => Ok(Some(Node::Value(n))),
            Tok::Question => Ok(Some(Node::Atom("?".into()))),
            other => Err(format!("unexpected token {other:?}")),
        }
    }
}

fn atom(node: Option<&Node>) -> Option<&str> {
    match node {
        Some(Node::Atom(s)) => Some(s.as_str()),
        _ => None,
    }
}

fn parse_func(module: &mut Module, items: &[Node]) -> Result<(), String> {
    // (func @name (args ...) (result type) (block ...))
    let mut i = 1;
    let name = match items.get(i) {
        Some(Node::Atom(s)) if s.starts_with('@') => s[1..].to_string(),
        other => return Err(format!("expected function name, got {other:?}")),
    };
    i += 1;
    let args_node = match items.get(i) {
        Some(Node::List(list)) if atom(list.first()) == Some("args") => list,
        other => return Err(format!("expected (args ...), got {other:?}")),
    };
    i += 1;
    let mut arg_ids = Vec::new();
    let mut arg_types = Vec::new();
    for arg in &args_node[1..] {
        let Node::List(pair) = arg else {
            return Err("arg must be (name type)".into());
        };
        let Some(Node::Value(id)) = pair.first() else {
            return Err("arg name must be %id".into());
        };
        let ty = parse_type(pair.get(1).ok_or("arg type missing")?)?;
        arg_ids.push(*id);
        arg_types.push(ty);
    }
    let result_node = match items.get(i) {
        Some(Node::List(list)) if atom(list.first()) == Some("result") => list,
        other => return Err(format!("expected (result type), got {other:?}")),
    };
    i += 1;
    let result = parse_type(result_node.get(1).ok_or("result type missing")?)?;
    let block_node = match items.get(i) {
        Some(Node::List(list)) if atom(list.first()) == Some("block") => list,
        other => return Err(format!("expected (block ...), got {other:?}")),
    };
    let (_func, entry) = module.add_function(name, arg_types, result);
    let function = module.functions.last().unwrap();
    let mut value_map: BTreeMap<u32, ValueId> = BTreeMap::new();
    for (text_id, &vid) in arg_ids.iter().zip(function.args.iter()) {
        value_map.insert(*text_id, vid);
    }
    parse_ops(module, entry, &block_node[1..], &mut value_map)?;
    Ok(())
}

fn parse_ops(
    module: &mut Module,
    block: BlockId,
    items: &[Node],
    value_map: &mut BTreeMap<u32, ValueId>,
) -> Result<(), String> {
    for item in items {
        let Node::List(node) = item else {
            return Err("op must be a list".into());
        };
        let head = atom(node.first()).ok_or("op head missing")?;
        if head == "return" {
            let mut operands = Vec::new();
            for arg in &node[1..] {
                operands.push(resolve(arg, value_map)?);
            }
            module.add_op(
                block,
                "std.return",
                operands,
                Vec::new(),
                BTreeMap::new(),
                Vec::new(),
            );
            continue;
        }
        if head != "op" {
            return Err(format!("unknown op form {head}"));
        }
        let name = atom(node.get(1)).ok_or("op name missing")?.to_string();
        let operand_node = match node.get(2) {
            Some(Node::List(list)) => list,
            other => return Err(format!("expected operand list, got {other:?}")),
        };
        let mut operands = Vec::new();
        for arg in operand_node {
            operands.push(resolve(arg, value_map)?);
        }
        let result_node = match node.get(3) {
            Some(Node::List(list)) if atom(list.first()) == Some("result") => list,
            other => return Err(format!("expected (result ...), got {other:?}")),
        };
        let mut result_ids = Vec::new();
        let mut result_types = Vec::new();
        let mut j = 1;
        while j < result_node.len() {
            let Some(Node::Value(id)) = result_node.get(j) else {
                return Err("result must be (%id type)".into());
            };
            let ty = parse_type(result_node.get(j + 1).ok_or("result type missing")?)?;
            result_ids.push(*id);
            result_types.push(ty);
            j += 2;
        }
        let attrs = match node.get(4) {
            Some(Node::List(list)) if atom(list.first()) == Some("attrs") => parse_attrs(list)?,
            None => BTreeMap::new(),
            Some(other) => return Err(format!("expected (attrs ...), got {other:?}")),
        };
        let (_op, vids) = module.add_op(block, name, operands, result_types, attrs, Vec::new());
        for (text_id, vid) in result_ids.into_iter().zip(vids) {
            value_map.insert(text_id, vid);
        }
    }
    Ok(())
}

fn resolve(node: &Node, map: &BTreeMap<u32, ValueId>) -> Result<ValueId, String> {
    match node {
        Node::Value(id) => map
            .get(id)
            .copied()
            .ok_or_else(|| format!("use of undefined %{id}")),
        other => Err(format!("expected %value, got {other:?}")),
    }
}

fn parse_attrs(list: &[Node]) -> Result<BTreeMap<String, Attr>, String> {
    let mut attrs = BTreeMap::new();
    for item in &list[1..] {
        let Node::List(pair) = item else {
            return Err("attr must be (key value)".into());
        };
        let key = atom(pair.first()).ok_or("attr key missing")?.to_string();
        let value = match pair.get(1) {
            Some(Node::Str(s)) => Attr::Str(s.clone()),
            Some(Node::Int(n)) => Attr::Int(*n),
            Some(Node::Atom(s)) if s == "true" => Attr::Bool(true),
            Some(Node::Atom(s)) if s == "false" => Attr::Bool(false),
            other => return Err(format!("bad attr value {other:?}")),
        };
        attrs.insert(key, value);
    }
    Ok(attrs)
}

fn parse_type(node: &Node) -> Result<Type, String> {
    let Node::List(items) = node else {
        return Err("type must be a list".into());
    };
    let head = atom(items.first()).ok_or("type head missing")?;
    match head {
        "i64" => Ok(Type::I64),
        "i32" => Ok(Type::I32),
        "bool" => Ok(Type::Bool),
        "text" => Ok(Type::Text),
        "token" => Ok(Type::Token),
        "table" => Ok(Type::Table(
            atom(items.get(1)).ok_or("table name missing")?.to_string(),
        )),
        "other" => Ok(Type::Other(
            atom(items.get(1))
                .ok_or("other raw type missing")?
                .to_string(),
        )),
        "decimal" => {
            let precision = match items.get(1) {
                Some(Node::Int(n)) => Some(*n as u8),
                _ => None,
            };
            let scale = match items.get(2) {
                Some(Node::Int(n)) => Some(*n as i8),
                _ => None,
            };
            Ok(Type::Decimal { precision, scale })
        }
        "col" => Ok(Type::Col(Box::new(parse_type(
            items.get(1).ok_or("col type missing")?,
        )?))),
        "tuple" => {
            let mut types = Vec::new();
            for item in &items[1..] {
                types.push(parse_type(item)?);
            }
            Ok(Type::Tuple(types))
        }
        "rel" => {
            let mut columns = Vec::new();
            for item in &items[1..] {
                let Node::List(col) = item else {
                    return Err("rel column must be a list".into());
                };
                let name = atom(col.first()).ok_or("column name missing")?.to_string();
                let ty = parse_type(col.get(1).ok_or("column type missing")?)?;
                let nullable = matches!(col.get(2), Some(Node::Atom(s)) if s == "?");
                columns.push(ColumnType { name, ty, nullable });
            }
            Ok(Type::Rel(RelType { columns }))
        }
        other => Err(format!("unknown type ({other} ...)")),
    }
}
