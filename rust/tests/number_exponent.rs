//! ADR-0048: a number literal may carry an exponent (`1e21`, `1.0e-12`, `1.5E+3`). The lexer takes
//! `(e|E) [+|-] digits` only when a digit follows, a literal with an exponent is a float, its value is
//! the nearest f64 Rust reads from the text, and a literal that is not finite (`1e999`) is refused.

use capy_core::domain::ast::Expr;
use capy_core::domain::token::TokenKind;
use capy_core::orchestrator::features::{make_lexer, value_parser};

fn tokens(src: &str) -> Vec<(TokenKind, String)> {
    make_lexer::tokenize(src)
        .expect("lex")
        .into_iter()
        .filter(|t| !matches!(t.kind, TokenKind::Newline | TokenKind::Eof))
        .map(|t| (t.kind, t.text))
        .collect()
}

fn texts(src: &str) -> Vec<String> {
    tokens(src).into_iter().map(|(_, t)| t).collect()
}

fn parse(src: &str) -> Result<Expr, String> {
    let toks = make_lexer::tokenize(src).map_err(|e| e.to_string())?;
    let mut r = value_parser::SliceReader::new(toks);
    value_parser::parse_value(&mut r, &[]).map_err(|e| e.to_string())
}

fn float_of(src: &str) -> f64 {
    match parse(src).expect("parse") {
        Expr::Number(n) => {
            assert!(!n.is_int, "{src} must be a float");
            n.f
        }
        other => panic!("{src}: not a number: {other:?}"),
    }
}

#[test]
fn an_exponent_is_part_of_one_number_token() {
    for src in ["1e21", "1E21", "1.0e-12", "1.5E+3", "2.02226624879595063154e-21", "-4e2"] {
        let t = tokens(src);
        assert_eq!(t.len(), 1, "{src}: {t:?}");
        assert_eq!(t[0].0, TokenKind::Number);
        assert_eq!(t[0].1, src);
    }
}

#[test]
fn an_exponent_literal_is_a_float_read_as_rust_reads_it() {
    assert_eq!(float_of("1e21"), 1e21);
    assert_eq!(float_of("1E21"), 1e21);
    assert_eq!(float_of("1.0e-12"), 1.0e-12);
    assert_eq!(float_of("1.5E+3"), 1500.0);
    assert_eq!(float_of("2.02226624879595063154e-21"), "2.02226624879595063154e-21".parse::<f64>().unwrap());
    assert_eq!(float_of("-2e3"), -2000.0);
}

#[test]
fn a_literal_beyond_the_float_range_is_a_float_node_the_host_decides() {
    assert_eq!(float_of("1e999"), f64::INFINITY);
    assert_eq!(float_of("-1e999"), f64::NEG_INFINITY);
    assert_eq!(float_of("1.0E+400"), f64::INFINITY);
}

#[test]
fn the_ast_json_writes_such_a_literal_as_a_number_out_of_range() {
    use capy_core::gojson::with_infinity_as_range;
    use capy_core::domain::val::Val;
    let v = Val::Float(f64::INFINITY);
    assert_eq!(with_infinity_as_range(|| capy_core::gojson::marshal(&v)), "1e999");
    assert_eq!(with_infinity_as_range(|| capy_core::gojson::marshal(&Val::Float(f64::NEG_INFINITY))), "-1e999");
    // outside the AST writer an infinity is still the empty text Go's helpers give
    assert_eq!(capy_core::gojson::marshal(&v), "");
}

#[test]
fn an_e_without_a_digit_is_not_part_of_the_number() {
    assert_eq!(texts("1.e"), ["1", ".", "e"]);
    assert_eq!(texts("2else"), ["2", "else"]);
    assert_eq!(texts("a.e1"), ["a", ".", "e1"]);
    assert_eq!(texts("3e"), ["3", "e"]);
    assert_eq!(texts("3e+"), ["3", "e", "+"]);
    assert_eq!(texts("3e+x"), ["3", "e", "+", "x"]);
}

#[test]
fn plain_numbers_are_unchanged() {
    assert_eq!(texts("12 3.5"), ["12", "3.5"]);
    assert!(matches!(parse("12").unwrap(), Expr::Number(n) if n.is_int && n.i == 12));
    assert_eq!(float_of("3.25"), 3.25);
}
