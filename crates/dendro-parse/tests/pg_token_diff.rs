//! P1 词法差分 harness：人工对照 grammar/pg/scan.l 核验的目标 token 序列。
//!
//! 覆盖任务书点名形态：dollar-quote、操作符自解析（内嵌注释/尾部 +/-/组合回退）、
//! E'' 转义族、unicode 标识符（U&".." + UESCAPE 前瞻）、数字族（0x/0o/0b/_
//! 分隔/1..10）、quotecontinue、N'..'、junk 错误族。
//!
//! 期望序列格式：(token 名, 值)——单字符 token 的 bison 命名为 "'('" 形式；
//! 关键字 token 用 yytname 名（SELECT_P 等）；值列 None 表示无 yylval 载荷。

use dendro_parse::dialect::pg::lexer::{tokenize, PgToken};

fn name_of(t: &PgToken) -> String {
    // 统一公式：符号号 = YYTRANSLATE[外部码]，名 = YYTNAME[符号号]
    // （命名 token 的外部码=bison 枚举值，单字符=ASCII）
    use dendro_parse::dialect::pg::tables_gen::{YYTNAME, YYTRANSLATE};
    let internal = if (t.sym as usize) < YYTRANSLATE.len() {
        YYTRANSLATE[t.sym as usize] as usize
    } else {
        t.sym as usize
    };
    YYTNAME.get(internal).map(|s| s.to_string()).unwrap_or_else(|| format!("sym({})", t.sym))
}

type Expect<'a> = &'a [(&'a str, Option<&'a str>)];

fn check(sql: &str, expect: Expect) {
    match tokenize(sql) {
        Ok(toks) => {
            let mut bad = Vec::new();
            if toks.len() != expect.len() {
                bad.push(format!(
                    "token 数不符: got {} want {}",
                    toks.len(),
                    expect.len()
                ));
            }
            for (i, (name, val)) in expect.iter().enumerate() {
                let t = toks.get(i);
                let got_name = t.map(name_of).unwrap_or_default();
                if got_name != *name {
                    bad.push(format!("[{i}] 名不符: got {got_name} want {name}"));
                    continue;
                }
                let gv = t.and_then(|x| x.sval.clone());
                match val {
                    Some(want) => {
                        if gv.as_deref() != Some(*want) {
                            bad.push(format!(
                                "[{i}] 值不符 ({name}): got {:?} want {want:?}",
                                gv
                            ));
                        }
                    }
                    None => {
                        if let Some(g) = gv {
                            bad.push(format!("[{i}] 意外载荷 ({name}): {g:?}"));
                        }
                    }
                }
                if let Some(want_ival) = t.and_then(|x| x.ival) {
                    let _ = want_ival; // ICONST/PARAM 的值在专用用例检查
                }
            }
            if !bad.is_empty() {
                panic!(
                    "差分失败: {sql}\n  got: {:?}\n  want: {:?}\n{}",
                    toks.iter().map(|t| (name_of(t), t.sval.clone(), t.ival)).collect::<Vec<_>>(),
                    expect,
                    bad.join("\n")
                );
            }
        }
        Err(e) => panic!("差分失败（词法错误）: {sql} => {e}"),
    }
}

fn check_err(sql: &str, want_msg: &str) {
    match tokenize(sql) {
        Ok(toks) => panic!("期望词法错误但成功: {sql} => {} 个 token", toks.len()),
        Err(e) => {
            let m = format!("{e}");
            assert!(
                m.contains(want_msg),
                "错误消息不符: want {want_msg:?} got {m:?}"
            );
        }
    }
}

#[test]
fn basic() {
    check(
        "SELECT 1 FROM t WHERE x = 2;",
        &[
            ("SELECT", None),
            ("ICONST", None),
            ("FROM", None),
            ("IDENT", Some("t")),
            ("WHERE", None),
            ("IDENT", Some("x")),
            ("'='", None),
            ("ICONST", None),
            ("';'", None),
        ],
    );
    // 关键字大小写不敏感；IDENT 折叠
    check(
        "SeLeCt Foo",
        &[("SELECT", None), ("IDENT", Some("foo"))],
    );
}

#[test]
fn dollar_quote() {
    check(
        "$fn$any $1 text$fn$",
        &[("SCONST", Some("any $1 text"))],
    );
    check(
        "$a$x$a$",
        &[("SCONST", Some("x"))],
    );
    check(
        "SELECT $$it$$",
        &[
            ("SELECT", None),
            ("SCONST", Some("it")),
        ],
    );
    check(
        "$tag1$x$tag1$",
        &[("SCONST", Some("x"))],
    );
    // dolqfailed：$x 无闭合 → '$' 字符 token + IDENT
    check(
        "$x abc",
        &[("'$'", None), ("IDENT", Some("x")), ("IDENT", Some("abc"))],
    );
}

#[test]
fn escape_strings() {
    // E'' 转义族
    check(
        "E'a\\tb\\nc\\x41\\101\\\\d\\''",
        &[("SCONST", Some("a\tb\ncAA\\d'"))],
    );
    // \uXXXX 与代理对（U+1F600 = \uD83D\uDE00）
    check(
        "E'\\u0041\\uD83D\\uDE00'",
        &[("SCONST", Some("A\u{1F600}"))],
    );
    // 标准符合串：反斜杠是普通字符
    check(
        "SELECT 'a\\'b'",
        &[
            ("SELECT", None),
            ("SCONST", Some("a\\'b")),
        ],
    );
    // quotecontinue：换行续接
    check(
        "SELECT 'ab'\n'cd'",
        &[
            ("SELECT", None),
            ("SCONST", Some("abcd")),
        ],
    );
    // '' → 单引号
    check(
        "SELECT 'a''b'",
        &[
            ("SELECT", None),
            ("SCONST", Some("a'b")),
        ],
    );
    // U&'..' → USCONST（原文含转义；解码属语法层）
    check(
        "U&'d\\0061t'",
        &[("USCONST", Some("d\\0061t"))],
    );
}

#[test]
fn unicode_identifiers() {
    // U&".." + UESCAPE 前瞻：NOT_LA 式替换不影响 token 类型
    // base_yylex 将 UIDENT + UESCAPE + SCONST 合并为单个 UIDENT
    // （escape 字符经 lexer.uescape 传递给语法层）
    check(
        "U&\"d\\0061t\" UESCAPE '+'",
        &[("UIDENT", Some("d\\0061t"))],
    );
    // U& 后非引号 → IDENT "u"
    check("U& x", &[("IDENT", Some("u")), ("IDENT", Some("x"))]);
    // 非引号双引号标识符
    check(
        "\"MyTable\"",
        &[("IDENT", Some("mytable"))],
    );
    // UIDENT
    check(
        "U&\"MyTable\"",
        &[("UIDENT", Some("MyTable"))],
    );
}

#[test]
fn operators_self_parsing() {
    // 内嵌注释截断：'-' 单字符回退（self 集合）
    check(
        "a-/*x*/b",
        &[
            ("IDENT", Some("a")),
            ("'-'", None),
            ("IDENT", Some("b")),
        ],
    );
    check(
        "a--comment\nb",
        &[
            ("IDENT", Some("a")),
            ("IDENT", Some("b")),
        ],
    );
    // 尾部 +/- 剥离（无特殊前导字符）：'=-' → '='
    check(
        "=-",
        &[("'='", None)],
    );
    // 有特殊前导字符则保留：'?-' → Op
    check(
        "?-",
        &[("Op", Some("?-"))],
    );
    // '@->' 含 @ → 保留整体
    check(
        "@->",
        &[("Op", Some("@->"))],
    );
    // 组合回退
    check(
        "=> <= >= <> !=",
        &[
            ("EQUALS_GREATER", None),
            ("LESS_EQUALS", None),
            ("GREATER_EQUALS", None),
            ("NOT_EQUALS", None),
            ("NOT_EQUALS", None),
        ],
    );
    // 一般多字符 Op
    check(
        "-> || <@ ?|",
        &[
            ("Op", Some("->")),
            ("Op", Some("||")),
            ("Op", Some("<@")),
            ("Op", Some("?|")),
        ],
    );
    // self 单字符
    check(
        "(a.b)[c]; d:e+f*g/h%i^j<k>l=m",
        &[
            ("'('", None),
            ("IDENT", Some("a")),
            ("'.'", None),
            ("IDENT", Some("b")),
            ("')'", None),
            ("'['", None),
            ("IDENT", Some("c")),
            ("']'", None),
            ("';'", None),
            ("IDENT", Some("d")),
            ("':'", None),
            ("IDENT", Some("e")),
            ("'+'", None),
            ("IDENT", Some("f")),
            ("'*'", None),
            ("IDENT", Some("g")),
            ("'/'", None),
            ("IDENT", Some("h")),
            ("'%'", None),
            ("IDENT", Some("i")),
            ("'^'", None),
            ("IDENT", Some("j")),
            ("'<'", None),
            ("IDENT", Some("k")),
            ("'>'", None),
            ("IDENT", Some("l")),
            ("'='", None),
        ],
    );
}

#[test]
fn numbers_and_params() {
    check(
        "0x1F 0o17 0b101 1_000",
        &[
            ("ICONST", None),
            ("ICONST", None),
            ("ICONST", None),
            ("ICONST", None),
        ],
    );
    // 十六进制值核对
    let toks = tokenize("0x1F 0o17 0b101").unwrap();
    assert_eq!(toks[0].ival, Some(31));
    assert_eq!(toks[1].ival, Some(15));
    assert_eq!(toks[2].ival, Some(5));
    // 溢出 → FCONST
    check(
        "2147483648",
        &[("FCONST", Some("2147483648"))],
    );
    // FCONST 形态
    check(
        "1.5 1.5e3 .5 4.6e-7",
        &[
            ("FCONST", Some("1.5")),
            ("FCONST", Some("1.5e3")),
            ("FCONST", Some(".5")),
            ("FCONST", Some("4.6e-7")),
        ],
    );
    // 1..10 → ICONST DOT_DOT ICONST
    check(
        "1..10",
        &[
            ("ICONST", None),
            ("DOT_DOT", None),
            ("ICONST", None),
        ],
    );
    // 参数
    let toks = tokenize("$1 $42").unwrap();
    assert_eq!(toks[0].sym, name_num("PARAM"));
    assert_eq!(toks[0].ival, Some(1));
    assert_eq!(toks[1].ival, Some(42));
}

fn name_num(name: &str) -> i32 {
    use dendro_parse::dialect::pg::tables_gen::YYTNAME;
    YYTNAME.iter().position(|n| *n == name).unwrap() as i32
}

#[test]
fn nchar_and_bitstrings() {
    // N'..' → NCHAR 关键字 + 普通串
    check(
        "N'abc'",
        &[
            ("NCHAR", None),
            ("SCONST", Some("abc")),
        ],
    );
    check(
        "B'101' X'FF'",
        &[
            ("BCONST", Some("b101")),
            ("XCONST", Some("xFF")),
        ],
    );
}

#[test]
fn typecast_and_specials() {
    check(
        "a::int w..z x:=1",
        &[
            ("IDENT", Some("a")),
            ("TYPECAST", None),
            ("IDENT", Some("int")),
            ("IDENT", Some("w")),
            ("DOT_DOT", None),
            ("IDENT", Some("z")),
            ("IDENT", Some("x")),
            ("COLON_EQUALS", None),
            ("ICONST", None),
        ],
    );
    // base_yylex 前瞻：NOT LA 变换
    check(
        "x NOT LIKE y",
        &[
            ("IDENT", Some("x")),
            ("NOT_LA", None),
            ("LIKE", None),
            ("IDENT", Some("y")),
        ],
    );
    check(
        "SELECT x WITH TIME",
        &[
            ("SELECT", None),
            ("IDENT", Some("x")),
            ("WITH_LA", None),
            ("TIME", None),
        ],
    );
    check(
        "f(x) WITHIN GROUP (ORDER BY x)",
        &[
            ("IDENT", Some("f")),
            ("'('", None),
            ("IDENT", Some("x")),
            ("')'", None),
            ("WITHIN", None),
            ("GROUP_P", None),
            ("'('", None),
            ("ORDER", None),
            ("BY", None),
            ("IDENT", Some("x")),
            ("')'", None),
        ],
    );
}

#[test]
fn comments() {
    check(
        "-- line comment\nSELECT 1",
        &[
            ("SELECT", None),
            ("ICONST", None),
        ],
    );
    // 嵌套块注释
    check(
        "/* a /* b */ c */ SELECT 1",
        &[
            ("SELECT", None),
            ("ICONST", None),
        ],
    );
}

#[test]
fn junk_errors() {
    check_err("123abc", "trailing junk after numeric literal");
    check_err("$1x", "trailing junk after parameter");
    check_err("0x", "invalid hexadecimal integer");
    check_err("1.2abc", "trailing junk after numeric literal");
    check_err("\"\"", "zero-length delimited identifier");
    check_err("E'a\\u12'", "invalid Unicode escape");
}
