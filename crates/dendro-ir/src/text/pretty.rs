//! MLIR-like pretty text form.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::model::{Attr, BlockId, ColumnType, FuncId, Module, OpId, RelType, Type, ValueId};
use crate::text::lex::{escape_string, lex, Tok};

pub fn print(module: &Module) -> String {
    let mut out = String::new();
    out.push_str("module {\n");
    for (func_index, func) in module.functions.iter().enumerate() {
        let func_id = FuncId(func_index as u32);
        let _ = write!(out, "  func @{}(", func.name);
        for (i, &arg) in func.args.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(
                out,
                "%{}: {}",
                arg.0,
                print_type(&module.values[arg.0 as usize].ty)
            );
        }
        let _ = writeln!(out, ") -> {} {{", print_type(&func.result));
        print_region(module, func.body, func_id, 2, &mut out);
        out.push_str("  }\n");
    }
    out.push_str("}\n");
    out
}

fn print_region(
    module: &Module,
    region_id: crate::model::RegionId,
    func: FuncId,
    indent: usize,
    out: &mut String,
) {
    let region = &module.regions[region_id.0 as usize];
    let multiple = region.blocks.len() > 1;
    for (block_index, &block_id) in region.blocks.iter().enumerate() {
        let block = &module.blocks[block_id.0 as usize];
        if multiple {
            let _ = write!(out, "{:indent$}^bb{block_index}", "");
            if !block.args.is_empty() {
                out.push('(');
                for (i, &arg) in block.args.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    let _ = write!(
                        out,
                        "%{}: {}",
                        arg.0,
                        print_type(&module.values[arg.0 as usize].ty)
                    );
                }
                out.push(')');
            }
            out.push_str(":\n");
        }
        for &op_id in &block.ops {
            print_op(module, op_id, indent + 2, out);
        }
        let _ = block_index;
    }
    let _ = func;
}

fn print_op(module: &Module, op_id: OpId, indent: usize, out: &mut String) {
    let op = &module.ops[op_id.0 as usize];
    let _ = write!(out, "{:indent$}", "");
    if !op.results.is_empty() {
        for (i, &result) in op.results.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "%{}", result.0);
        }
        out.push_str(" = ");
    }
    out.push_str(&op.name);
    for &operand in &op.operands {
        let _ = write!(out, " %{}", operand.0);
    }
    if !op.results.is_empty() {
        out.push_str(" : ");
        for (i, &result) in op.results.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&print_type(&module.values[result.0 as usize].ty));
        }
    }
    if !op.attrs.is_empty() {
        out.push_str(" {");
        for (i, (k, v)) in op.attrs.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "{k} = {}", print_attr(v));
        }
        out.push('}');
    }
    if !op.regions.is_empty() {
        out.push_str(" {");
        out.push('\n');
        for (i, &region) in op.regions.iter().enumerate() {
            if i > 0 {
                out.push_str("    },\n");
            }
            print_region(module, region, FuncId(0), indent + 2, out);
        }
        out.push_str("    }");
    }
    out.push('\n');
}

pub fn print_type(ty: &Type) -> String {
    match ty {
        Type::I64 => "!i64".into(),
        Type::I32 => "!i32".into(),
        Type::Bool => "!bool".into(),
        Type::Text => "!text".into(),
        Type::Token => "!token".into(),
        Type::Other(raw) => format!("!other<{raw}>"),
        Type::Decimal { precision, scale } => match (precision, scale) {
            (Some(p), Some(s)) => format!("!decimal<{p},{s}>"),
            (Some(p), None) => format!("!decimal<{p}>"),
            _ => "!decimal<>".into(),
        },
        Type::Table(name) => format!("!table<{name}>"),
        Type::Col(inner) => format!("!col<{}>", print_type(inner)),
        Type::Tuple(items) => {
            let items = items.iter().map(print_type).collect::<Vec<_>>().join(", ");
            format!("!tuple<{items}>")
        }
        Type::Rel(rel) => {
            let cols = rel
                .columns
                .iter()
                .map(|c| {
                    let nullable = if c.nullable { "?" } else { "" };
                    format!("{}: {}{nullable}", c.name, print_type(&c.ty))
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("!rel<{cols}>")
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
// Parser
// ---------------------------------------------------------------------------

pub fn parse(src: &str) -> Result<Module, String> {
    let mut p = Parser {
        toks: lex(src)?,
        pos: 0,
        module: Module::new(),
        value_map: BTreeMap::new(),
        block: None,
    };
    p.parse_module()?;
    Ok(p.module)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    module: Module,
    value_map: BTreeMap<u32, ValueId>,
    block: Option<BlockId>,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Option<Tok> {
        let tok = self.toks.get(self.pos).cloned();
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek(), Some(Tok::Newline)) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, want: Tok) -> Result<(), String> {
        match self.next() {
            Some(tok) if tok == want => Ok(()),
            other => Err(format!("expected {want:?}, got {other:?}")),
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        match self.next() {
            Some(Tok::Ident(s)) => Ok(s),
            other => Err(format!("expected identifier, got {other:?}")),
        }
    }

    fn parse_module(&mut self) -> Result<(), String> {
        self.skip_newlines();
        if self.expect_ident()? != "module" {
            return Err("expected module".into());
        }
        self.expect(Tok::LBrace)?;
        self.skip_newlines();
        while !matches!(self.peek(), Some(Tok::RBrace)) {
            self.parse_func()?;
            self.skip_newlines();
        }
        self.expect(Tok::RBrace)?;
        Ok(())
    }

    fn parse_func(&mut self) -> Result<(), String> {
        self.skip_newlines();
        if self.expect_ident()? != "func" {
            return Err("expected func".into());
        }
        self.expect(Tok::At)?;
        let name = self.expect_ident()?;
        self.expect(Tok::LParen)?;
        let mut arg_ids = Vec::new();
        let mut arg_types = Vec::new();
        while !matches!(self.peek(), Some(Tok::RParen)) {
            let Tok::Percent(id) = self.next().ok_or("expected arg value id")? else {
                return Err("expected %arg".into());
            };
            self.expect(Tok::Colon)?;
            let ty = self.parse_type()?;
            arg_ids.push(id);
            arg_types.push(ty);
            if matches!(self.peek(), Some(Tok::Comma)) {
                self.pos += 1;
            }
        }
        self.expect(Tok::RParen)?;
        self.expect(Tok::Arrow)?;
        let result = self.parse_type()?;
        self.expect(Tok::LBrace)?;
        self.skip_newlines();
        let (_func, entry) = self.module.add_function(name, arg_types, result);
        for (text_id, &vid) in arg_ids
            .iter()
            .zip(self.module.functions.last().unwrap().args.iter())
        {
            self.value_map.insert(*text_id, vid);
        }
        self.block = Some(entry);
        while !matches!(self.peek(), Some(Tok::RBrace)) {
            self.skip_newlines();
            if matches!(self.peek(), Some(Tok::RBrace)) {
                break;
            }
            self.parse_op_line()?;
        }
        self.expect(Tok::RBrace)?;
        self.block = None;
        Ok(())
    }

    fn parse_op_line(&mut self) -> Result<(), String> {
        self.skip_newlines();
        let mut result_ids = Vec::new();
        let mut result_types = Vec::new();
        let name = if matches!(self.peek(), Some(Tok::Percent(_))) {
            loop {
                match self.next() {
                    Some(Tok::Percent(id)) => result_ids.push(id),
                    other => return Err(format!("expected result %id, got {other:?}")),
                }
                if matches!(self.peek(), Some(Tok::Comma)) {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            self.expect(Tok::Eq)?;
            self.expect_ident()?
        } else {
            self.expect_ident()?
        };

        let mut operands = Vec::new();
        while matches!(self.peek(), Some(Tok::Percent(_))) {
            let Some(Tok::Percent(id)) = self.next() else {
                unreachable!()
            };
            let vid = *self
                .value_map
                .get(&id)
                .ok_or_else(|| format!("use of undefined %{id}"))?;
            operands.push(vid);
        }

        if matches!(self.peek(), Some(Tok::Colon)) {
            self.pos += 1;
            loop {
                result_types.push(self.parse_type()?);
                if matches!(self.peek(), Some(Tok::Comma)) {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }

        let attrs = if matches!(self.peek(), Some(Tok::LBrace)) {
            self.parse_attrs()?
        } else {
            BTreeMap::new()
        };
        if matches!(self.peek(), Some(Tok::Newline)) {
            self.pos += 1;
        }
        if !result_ids.is_empty() && result_ids.len() != result_types.len() {
            return Err(format!(
                "op {name}: {} result ids but {} result types",
                result_ids.len(),
                result_types.len()
            ));
        }
        let block = self.block.ok_or("op outside function")?;
        let (_op, vids) =
            self.module
                .add_op(block, name, operands, result_types, attrs, Vec::new());
        for (text_id, vid) in result_ids.into_iter().zip(vids) {
            self.value_map.insert(text_id, vid);
        }
        Ok(())
    }

    fn parse_attrs(&mut self) -> Result<BTreeMap<String, Attr>, String> {
        self.expect(Tok::LBrace)?;
        let mut attrs = BTreeMap::new();
        while !matches!(self.peek(), Some(Tok::RBrace)) {
            self.skip_newlines();
            if matches!(self.peek(), Some(Tok::RBrace)) {
                break;
            }
            let key = self.expect_ident()?;
            self.expect(Tok::Eq)?;
            let value = match self.next() {
                Some(Tok::Str(s)) => Attr::Str(s),
                Some(Tok::Int(n)) => Attr::Int(n),
                Some(Tok::Ident(s)) if s == "true" => Attr::Bool(true),
                Some(Tok::Ident(s)) if s == "false" => Attr::Bool(false),
                other => return Err(format!("bad attr value: {other:?}")),
            };
            attrs.insert(key, value);
            if matches!(self.peek(), Some(Tok::Comma)) {
                self.pos += 1;
            }
        }
        self.expect(Tok::RBrace)?;
        Ok(attrs)
    }

    fn parse_type(&mut self) -> Result<Type, String> {
        self.expect(Tok::Bang)?;
        let head = self.expect_ident()?;
        match head.as_str() {
            "i64" => Ok(Type::I64),
            "i32" => Ok(Type::I32),
            "bool" => Ok(Type::Bool),
            "text" => Ok(Type::Text),
            "token" => Ok(Type::Token),
            "table" => {
                self.expect(Tok::LAngle)?;
                let name = self.expect_ident()?;
                self.expect(Tok::RAngle)?;
                Ok(Type::Table(name))
            }
            "other" => {
                self.expect(Tok::LAngle)?;
                let raw = self.expect_ident()?;
                self.expect(Tok::RAngle)?;
                Ok(Type::Other(raw))
            }
            "decimal" => {
                self.expect(Tok::LAngle)?;
                let mut precision = None;
                let mut scale = None;
                if !matches!(self.peek(), Some(Tok::RAngle)) {
                    if let Some(Tok::Int(n)) = self.next() {
                        precision = Some(n as u8);
                    }
                    if matches!(self.peek(), Some(Tok::Comma)) {
                        self.pos += 1;
                        if let Some(Tok::Int(n)) = self.next() {
                            scale = Some(n as i8);
                        }
                    }
                }
                self.expect(Tok::RAngle)?;
                Ok(Type::Decimal { precision, scale })
            }
            "col" => {
                self.expect(Tok::LAngle)?;
                let inner = self.parse_type()?;
                self.expect(Tok::RAngle)?;
                Ok(Type::Col(Box::new(inner)))
            }
            "tuple" => {
                self.expect(Tok::LAngle)?;
                let mut items = Vec::new();
                while !matches!(self.peek(), Some(Tok::RAngle)) {
                    items.push(self.parse_type()?);
                    if matches!(self.peek(), Some(Tok::Comma)) {
                        self.pos += 1;
                    }
                }
                self.expect(Tok::RAngle)?;
                Ok(Type::Tuple(items))
            }
            "rel" => {
                self.expect(Tok::LAngle)?;
                let mut columns = Vec::new();
                while !matches!(self.peek(), Some(Tok::RAngle)) {
                    let name = self.expect_ident()?;
                    if matches!(self.peek(), Some(Tok::Colon)) {
                        self.pos += 1;
                    }
                    let ty = self.parse_type()?;
                    let nullable = if matches!(self.peek(), Some(Tok::Question)) {
                        self.pos += 1;
                        true
                    } else {
                        false
                    };
                    columns.push(ColumnType { name, ty, nullable });
                    if matches!(self.peek(), Some(Tok::Comma)) {
                        self.pos += 1;
                    }
                }
                self.expect(Tok::RAngle)?;
                Ok(Type::Rel(RelType { columns }))
            }
            other => Err(format!("unknown type !{other}")),
        }
    }
}
