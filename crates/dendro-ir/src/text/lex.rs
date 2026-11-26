//! Minimal shared lexer for the two textual IR forms.

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    LParen,
    RParen,
    LBrace,
    RBrace,
    LAngle,
    RAngle,
    Colon,
    Comma,
    Eq,
    Arrow,
    At,
    Bang,
    Percent(u32),
    Question,
    Newline,
    Ident(String),
    Str(String),
    Int(i64),
}

pub fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        match c {
            b' ' | b'\t' | b'\r' => i += 1,
            b'\n' => {
                out.push(Tok::Newline);
                i += 1;
            }
            b'(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            b')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            b'{' => {
                out.push(Tok::LBrace);
                i += 1;
            }
            b'}' => {
                out.push(Tok::RBrace);
                i += 1;
            }
            b'<' => {
                out.push(Tok::LAngle);
                i += 1;
            }
            b'>' => {
                out.push(Tok::RAngle);
                i += 1;
            }
            b':' => {
                out.push(Tok::Colon);
                i += 1;
            }
            b',' => {
                out.push(Tok::Comma);
                i += 1;
            }
            b'=' => {
                out.push(Tok::Eq);
                i += 1;
            }
            b'?' => {
                out.push(Tok::Question);
                i += 1;
            }
            b'@' => {
                out.push(Tok::At);
                i += 1;
            }
            b'!' => {
                out.push(Tok::Bang);
                i += 1;
            }
            b'%' => {
                i += 1;
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if start == i {
                    return Err("expected digits after '%'".into());
                }
                let n: u32 = src[start..i]
                    .parse()
                    .map_err(|e| format!("bad value id: {e}"))?;
                out.push(Tok::Percent(n));
            }
            b'-' if i + 1 < bytes.len() && bytes[i + 1] == b'>' => {
                out.push(Tok::Arrow);
                i += 2;
            }
            b'-' => {
                let start = i;
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if start + 1 == i {
                    return Err("unexpected '-'".into());
                }
                let n: i64 = src[start..i]
                    .parse()
                    .map_err(|e| format!("bad integer: {e}"))?;
                out.push(Tok::Int(n));
            }
            b'"' => {
                i += 1;
                let mut s = String::new();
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
                            if i >= bytes.len() {
                                break;
                            }
                            let escaped = match bytes[i] {
                                b'n' => '\n',
                                b't' => '\t',
                                b'r' => '\r',
                                b'"' => '"',
                                b'\\' => '\\',
                                other => other as char,
                            };
                            s.push(escaped);
                            i += 1;
                        }
                        other => {
                            // Preserve UTF-8: operate on the original string for
                            // non-ASCII bytes by taking the next char.
                            if other < 0x80 {
                                s.push(other as char);
                                i += 1;
                            } else {
                                let ch = src[i..]
                                    .chars()
                                    .next()
                                    .ok_or_else(|| "invalid utf-8".to_string())?;
                                s.push(ch);
                                i += ch.len_utf8();
                            }
                        }
                    }
                }
                if !closed {
                    return Err("unterminated string literal".into());
                }
                out.push(Tok::Str(s));
            }
            b'/' if i + 1 < bytes.len() && bytes[i + 1] == b'/' => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            c if c.is_ascii_alphanumeric() || c == b'_' || c == b'.' => {
                let start = i;
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
                {
                    i += 1;
                }
                let text = &src[start..i];
                if let Ok(n) = text.parse::<i64>() {
                    out.push(Tok::Int(n));
                } else {
                    out.push(Tok::Ident(text.to_string()));
                }
            }
            other => return Err(format!("unexpected byte 0x{other:02x}")),
        }
    }
    Ok(out)
}

pub fn escape_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}
