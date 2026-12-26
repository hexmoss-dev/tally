use crate::decimal::{CalcError, Decimal};

use super::{
    MAX_EXPRESSION_CHARS, MAX_PAREN_DEPTH, evaluate, evaluate_preview, format_display_expr,
    sanitize_paste,
};

fn eval(expr: &str) -> String {
    evaluate(expr).expect("valid expression").format_ascii()
}

#[test]
fn operator_precedence_and_associativity() {
    assert_eq!(eval("2 + 3 * 4"), "14");
    assert_eq!(eval("20 - 12 / 3"), "16");
    assert_eq!(eval("10 - 3 - 2"), "5");
    assert_eq!(eval("24 / 6 / 2"), "2");
    assert_eq!(eval("0.1 + 0.2"), "0.3");
}

#[test]
fn nested_parentheses_and_implicit_multiplication() {
    assert_eq!(eval("(2 + 3) * 4"), "20");
    assert_eq!(eval("((1 + 2) * (3 + 4)) / 7"), "3");
    assert_eq!(eval("2(3 + 4)"), "14");
    assert_eq!(eval("(2 + 3)(4 + 5)"), "45");
    assert_eq!(eval("(2 + 3)4"), "20");
    assert_eq!(eval("2(-3)"), "-6");
    assert_eq!(eval("(2 + 3) - 4"), "1");
}

#[test]
fn unary_signs_and_unicode_operators() {
    assert_eq!(eval("-5 + 3"), "-2");
    assert_eq!(eval("2 * -3"), "-6");
    assert_eq!(eval("--7"), "7");
    assert_eq!(eval("10 \u{2212} 2 \u{00D7} 3 \u{00F7} 2"), "7");
}

#[test]
fn percent_semantics() {
    assert_eq!(eval("50%"), "0.5");
    assert_eq!(eval("200 * 15%"), "30");
    assert_eq!(eval("200 / 25%"), "800");
    assert_eq!(eval("200 + 10%"), "220");
    assert_eq!(eval("200 - 15%"), "170");
    assert_eq!(eval("50% + 25%"), "0.75");
    assert_eq!(eval("100 + (10%)"), "100.1");
    assert_eq!(eval("100 + 20% + 10%"), "132");
}

#[test]
fn errors_for_zero_division_overflow_and_bad_syntax() {
    assert_eq!(evaluate("5 / 0"), Err(CalcError::DivisionByZero));
    assert_eq!(evaluate("5 / (2 - 2)"), Err(CalcError::DivisionByZero));
    assert_eq!(evaluate("1e200 * 1e200"), Err(CalcError::Overflow));
    assert_eq!(evaluate("(2 + 3"), Err(CalcError::MismatchedParentheses));
    assert_eq!(evaluate("2 + 3)"), Err(CalcError::MismatchedParentheses));
    assert_eq!(evaluate(")"), Err(CalcError::MismatchedParentheses));
    assert_eq!(evaluate(""), Err(CalcError::InvalidExpression));
    assert_eq!(evaluate("2 +"), Err(CalcError::InvalidExpression));
    assert_eq!(evaluate("()"), Err(CalcError::InvalidExpression));
}

#[test]
fn respects_length_and_depth_bounds() {
    let deep = format!(
        "{}1{}",
        "(".repeat(MAX_PAREN_DEPTH + 1),
        ")".repeat(MAX_PAREN_DEPTH + 1)
    );
    assert_eq!(evaluate(&deep), Err(CalcError::InvalidExpression));

    let ok_deep = format!(
        "{}1{}",
        "(".repeat(MAX_PAREN_DEPTH),
        ")".repeat(MAX_PAREN_DEPTH)
    );
    assert_eq!(eval(&ok_deep), "1");

    let too_long = "1".repeat(MAX_EXPRESSION_CHARS + 1);
    assert_eq!(evaluate(&too_long), Err(CalcError::InvalidExpression));
}

#[test]
fn live_preview_auto_closes_and_suppresses_echoes_and_errors() {
    assert_eq!(evaluate_preview(""), None);
    assert_eq!(evaluate_preview("42"), None);
    assert_eq!(evaluate_preview("-42.5"), None);
    assert_eq!(evaluate_preview("12+"), None);
    assert_eq!(evaluate_preview("5/0"), None);
    assert_eq!(
        evaluate_preview("2*(3+4").map(Decimal::format_ascii),
        Some("14".to_owned())
    );
    assert_eq!(
        evaluate_preview("0.1+0.2").map(Decimal::format_ascii),
        Some("0.3".to_owned())
    );
}

#[test]
fn display_formatting_preserves_unary_minus_and_exponents() {
    assert_eq!(format_display_expr("2+3*4"), "2 + 3 \u{00D7} 4");
    assert_eq!(
        format_display_expr("-5+2*(-3)"),
        "\u{2212}5 + 2 \u{00D7} (\u{2212}3)"
    );
    assert_eq!(format_display_expr("1.5e-12+2"), "1.5e\u{2212}12 + 2");
    assert_eq!(format_display_expr("200+10%"), "200 + 10%");
}

#[test]
fn paste_sanitizer_accepts_unicode_and_commas_and_rejects_prose() {
    assert_eq!(
        sanitize_paste(" 2 \u{00D7} (3 + 4) "),
        Some("2*(3+4)".to_owned())
    );
    assert_eq!(sanitize_paste("3,14 + 0,86"), Some("3.14+0.86".to_owned()));
    assert_eq!(sanitize_paste("1,234.56 + 1"), Some("1234.56+1".to_owned()));
    assert_eq!(sanitize_paste("1,234,567"), Some("1234567".to_owned()));
    assert_eq!(sanitize_paste("\u{2212}42.5"), Some("-42.5".to_owned()));
    assert_eq!(sanitize_paste("hello world"), None);
    assert_eq!(sanitize_paste(""), None);
    assert_eq!(sanitize_paste("1 / 0"), None);
}

#[test]
fn paste_sanitizer_rejects_oversized_payloads() {
    let huge_spaces = format!("{}1+1", " ".repeat(5_000));
    assert_eq!(sanitize_paste(&huge_spaces), None);
    let huge_commas = format!("{}000", "1,".repeat(3_000));
    assert_eq!(sanitize_paste(&huge_commas), None);
}
