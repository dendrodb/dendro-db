//! 错误位置验收（P0）：解析失败必须响亮且带正确位置。

use dendro_parse::slt::parse;

#[test]
fn syntax_error_points_at_token() {
    // SELEC 1 —— 错误锚在 SELEC（offset 0..5）
    let e = parse("SELEC 1").expect_err("必须失败");
    let span = e.span();
    assert_eq!((span.start.offset, span.end.offset), (0, 5), "span: {e}");
    assert!(format!("{e}").contains("near \"SELEC\""), "诊断信息: {e}");
}

#[test]
fn syntax_error_position_second_line() {
    // 第二行的错误：位置按 \n 推进
    let e = parse("SELECT 1;\nSELEC 2").expect_err("必须失败");
    let span = e.span();
    assert_eq!(span.start.offset, 10);
    assert_eq!(span.start.line, 2, "span: {e}");
}

#[test]
fn illegal_token_position() {
    // 非法 token（! 后无 =）
    let e = parse("SELECT 1 ! 2").expect_err("必须失败");
    let span = e.span();
    assert_eq!((span.start.offset, span.end.offset), (9, 10), "span: {e}");
    assert!(format!("{e}").contains("unrecognized token"), "诊断信息: {e}");
}

#[test]
fn incomplete_input_anchored_at_eof() {
    let e = parse("SELECT * FROM").expect_err("必须失败");
    let span = e.span();
    assert_eq!(span.start.offset, 13, "span: {e}");
    assert!(format!("{e}").contains("incomplete input"), "诊断信息: {e}");
}

#[test]
fn unsupported_names_production() {
    // vtab 面（P0 显式不支持）：Unsupported 必须携带产生式名
    let e = parse("CREATE VIRTUAL TABLE t USING module(a, b)").expect_err("必须失败");
    match &e {
        dendro_parse::ParseError::Unsupported { production, .. } => {
            assert!(
                production.starts_with("create_vtab") || production.starts_with("vtab"),
                "产生式名应指向 vtab 族: {production}"
            );
        }
        other => panic!("期望 Unsupported，得到 {other}"),
    }
}
