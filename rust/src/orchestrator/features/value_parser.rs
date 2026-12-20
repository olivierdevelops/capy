//! Port of `orchestrator/features/value_parser.go`.

use crate::domain::ast::{CallExpr, CompareExpr, Expr, NumberLit, ObjLit, PathStep};
use crate::domain::errors::CapyError;
use crate::domain::token::{Token, TokenKind};
use crate::gofmt;

/// Port of the `tokReader` interface — the read-only token cursor used by the
/// value-expression parser. Both the outer pattern matcher and the inner DSL
/// parser implement it.
pub trait TokReader {
    fn peek(&self) -> Token;
    fn advance(&mut self) -> Token;
    fn save(&self) -> usize;
    fn restore(&mut self, p: usize);
}

/// Port of `contains`.
pub fn contains(s: &[String], x: &str) -> bool {
    s.iter().any(|v| v == x)
}

/// Port of `parseValue`.
///
/// Parses one value expression with an optional comparison tail. It stops at any
/// token in the `stop` set (literal stop tokens) or at statement-boundary
/// tokens (NEWLINE, EOF, INDENT, DEDENT).
pub fn parse_value<R: TokReader + ?Sized>(
    r: &mut R,
    stop: &[String],
) -> Result<Expr, CapyError> {
    parse_binary(r, stop, 0)
}

/// INC-2026-0002 — the value-expression parser is recursive descent and had no bound: about 20 000
/// nested parentheses overflowed an 8 MiB stack (far fewer on a smaller thread), and a stack overflow
/// cannot be caught as `Err`. `ARCH-003` requires every recursive descent to be bounded.
///
/// One unit is one entry into `parse_binary`, `parse_unary` or `parse_primary`; a parenthesised
/// level costs three, so an expression may nest 64 levels counting its own outermost one (63 pairs of
/// parentheses parse, the 64th is refused) — the same bound the capture matcher uses
/// (`MAX_PARSE_DEPTH`) and for the same reason: far beyond hand-written source, and inside the 2 MiB a
/// Rust test thread gets in a debug build.
const MAX_EXPR_DEPTH: u32 = 3 * 64;

thread_local! {
    static EXPR_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// The first (innermost-reached) bound error since the last [`clear_depth_error`]. The parenthesis
    /// rule tries a grouping first and discards the inner error before falling back to the call form,
    /// so the error cannot simply be returned; the statement matcher collects it from here instead
    /// (the same job `OuterP.depth_err` does for the capture bound).
    static EXPR_DEPTH_ERR: std::cell::RefCell<Option<CapyError>> = const { std::cell::RefCell::new(None) };
}

/// Forget any recorded bound error. Called before each outer expression parse.
pub fn clear_depth_error() {
    EXPR_DEPTH_ERR.with(|e| *e.borrow_mut() = None);
}

/// Take the bound error recorded by the expression parser, if it hit the bound since the last clear.
pub fn take_depth_error() -> Option<CapyError> {
    EXPR_DEPTH_ERR.with(|e| e.borrow_mut().take())
}

/// Counts one level of expression recursion; the level is released when the guard drops, including
/// on an early `?` return or an unwind.
struct DepthGuard;

impl DepthGuard {
    fn enter<R: TokReader + ?Sized>(r: &R) -> Result<DepthGuard, CapyError> {
        EXPR_DEPTH.with(|d| {
            if d.get() >= MAX_EXPR_DEPTH {
                let t = r.peek();
                let err = CapyError::new(
                    t.line,
                    t.col,
                    format!(
                        "expression nesting too deep (limit about {} nested parentheses) — \
the source nests further than the parser will follow",
                        MAX_EXPR_DEPTH / 3 - 1
                    ),
                );
                EXPR_DEPTH_ERR.with(|e| {
                    let mut e = e.borrow_mut();
                    if e.is_none() {
                        *e = Some(err.clone());
                    }
                });
                return Err(err);
            }
            d.set(d.get() + 1);
            Ok(DepthGuard)
        })
    }
}

impl Drop for DepthGuard {
    fn drop(&mut self) {
        EXPR_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    }
}

thread_local! {
    /// Non-zero while a primary is parsed as an operand of an operator or as a call argument.
    static OPERAND_POSITION: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

struct OperandPosition;

impl OperandPosition {
    fn enter() -> OperandPosition {
        OPERAND_POSITION.with(|c| c.set(c.get() + 1));
        OperandPosition
    }
}

impl Drop for OperandPosition {
    fn drop(&mut self) {
        OPERAND_POSITION.with(|c| c.set(c.get() - 1));
    }
}

/// PLAN-2026-0002 R10/R11 — precedence climbing.
///
/// Binding power, loosest first. All operators are LEFT-associative, so
/// `a - b - c` is `(a - b) - c` and not `a - (b - c)`.
///
/// ```text
///   1  or
///   2  and
///   3  ==  !=  <  >  <=  >=  <=>  in      ← comparison; `<=>` and `in` are Binary nodes
///   4  |
///   5  ^
///   6  &
///   7  <<  >>
///   8  +  -
///   9  *  /  %  @
///  10  prefix  -  ~                        ← parse_unary
///  11  **                                  ← RIGHT-associative: `a ** b ** c` is `a ** (b ** c)`
/// ```
///
/// (0.25.0: the levels above 3 were 4 and 5; bitwise, shifts, `@`, `**`, `in`, `<=>` and the prefix operators are new. The relative order of the old
/// operators is unchanged.)
///
/// Comparison keeps producing [`Expr::Compare`] rather than a binary node, so
/// every existing evaluator and round-trip path for comparisons is untouched;
/// only its PRECEDENCE changes, which is what R11 asks for.
fn binding_power(t: &crate::domain::token::Token) -> Option<(u8, &'static str)> {
    let text = t.text.as_str();
    match t.kind {
        TokenKind::Ident => match text {
            "or" => Some((1, "or")),
            "and" => Some((2, "and")),
            "in" => Some((3, "arith")),
            _ => None,
        },
        TokenKind::Punct => match text {
            "==" | "!=" | "<" | ">" | "<=" | ">=" => Some((3, "cmp")),
            "<=>" => Some((3, "arith")),
            "|" => Some((4, "arith")),
            "^" => Some((5, "arith")),
            "&" => Some((6, "arith")),
            "<<" | ">>" => Some((7, "arith")),
            "+" | "-" => Some((8, "arith")),
            "*" | "/" | "%" | "@" => Some((9, "arith")),
            "**" => Some((11, "arith")),
            _ => None,
        },
        _ => None,
    }
}

fn parse_binary<R: TokReader + ?Sized>(
    r: &mut R,
    stop: &[String],
    min_bp: u8,
) -> Result<Expr, CapyError> {
    let _depth = DepthGuard::enter(&*r)?;
    let mut left = parse_unary(r, stop)?;
    loop {
        let t = r.peek();
        let Some((bp, kind)) = binding_power(&t) else { break };
        if bp < min_bp || contains(stop, &t.text) {
            break;
        }
        let op = t.text.clone();
        r.advance();
        // Left-associative: the right operand binds tighter than this level.
        // `**` is right-associative: its right operand binds at the SAME level.
        let right = {
            let _operand = OperandPosition::enter();
            parse_binary(r, stop, if op == "**" { bp } else { bp + 1 })?
        };
        left = if kind == "cmp" {
            Expr::Compare(Box::new(CompareExpr { op, left, right }))
        } else {
            Expr::Binary(Box::new(crate::domain::ast::BinaryExpr { op, left, right }))
        };
    }
    Ok(left)
}

/// Port of `parseUnary`.
pub fn parse_unary<R: TokReader + ?Sized>(
    r: &mut R,
    stop: &[String],
) -> Result<Expr, CapyError> {
    let _depth = DepthGuard::enter(&*r)?;
    let t = r.peek();
    if t.kind == TokenKind::Ident && t.text == "not" && !contains(stop, "not") {
        r.advance();
        let _operand = OperandPosition::enter();
        let x = parse_unary(r, stop)?;
        return Ok(Expr::Not(Box::new(x)));
    }
    // `-x` and `~x`: tighter than `*`, looser than `**`, so `-2 ** 2` is `-(2 ** 2)`. A number literal already carries its own sign, so `-3` is
    // still the literal.
    if t.kind == TokenKind::Punct && (t.text == "-" || t.text == "~") && !contains(stop, &t.text) {
        r.advance();
        let _operand = OperandPosition::enter();
        let operand = parse_binary(r, stop, 11)?;
        return Ok(Expr::Unary(Box::new(crate::domain::ast::UnaryExpr { op: t.text.clone(), operand })));
    }
    parse_primary(r, stop)
}

/// A number literal from its source text, sign included. Go tries ParseInt first; ANY error
/// (syntax or range) falls through to ParseFloat, so an i64-overflowing literal becomes a float.
/// A literal with an exponent (`1e21`, `1.5E+3`) is always a float (ADR-0048): `i64` parsing
/// refuses it, so it reaches the float parse as it is. A literal beyond the f64 range (`1e999`) is a
/// float node holding an infinity, as an integer literal of more than 308 digits always was; the
/// engine does not decide what the host does with it (the AST JSON writes it as `1e999` / `-1e999`).
fn number_literal(text: &str) -> Result<Expr, CapyError> {
    if let Ok(i) = text.parse::<i64>() {
        return Ok(Expr::Number(NumberLit { is_int: true, i, f: 0.0 }));
    }
    match text.parse::<f64>() {
        Ok(f) => Ok(Expr::Number(NumberLit { is_int: false, i: 0, f })),
        Err(_) => Err(CapyError::msg(format!("bad number {}", gofmt::quote(text)))),
    }
}

/// When the current token is `-` and the next is a number starting in the very next column
/// of the same line, returns that number token. The reader is left where it was.
fn touching_number<R: TokReader + ?Sized>(r: &mut R) -> Option<crate::domain::token::Token> {
    let minus = r.peek();
    if minus.kind != TokenKind::Punct || minus.text != "-" {
        return None;
    }
    let saved = r.save();
    r.advance();
    let n = r.peek();
    r.restore(saved);
    (n.kind == TokenKind::Number && n.line == minus.line && n.col == minus.col + 1).then_some(n)
}

/// The arguments of `name(` ... `)`: values separated by commas (newlines inside the brackets are
/// skipped), each a full expression, so `fact(n - 1)` and `add(1 + 2, 3)` nest.
fn parse_touching_call<R: TokReader + ?Sized>(r: &mut R, name: String) -> Result<Expr, CapyError> {
    r.advance();
    let mut args: Vec<Expr> = Vec::new();
    loop {
        skip_newlines(r);
        if r.peek().kind == TokenKind::RParen {
            r.advance();
            return Ok(Expr::Call(CallExpr { name: vec![name], args }));
        }
        let _operand = OperandPosition::enter();
        args.push(parse_binary(r, &[], 0)?);
        skip_newlines(r);
        let next = r.peek();
        if next.kind == TokenKind::Punct && next.text == "," {
            r.advance();
        } else if next.kind != TokenKind::RParen {
            return Err(CapyError::msg("expected , or ) in call arguments"));
        }
    }
}

/// Port of `parsePrimary`.
pub fn parse_primary<R: TokReader + ?Sized>(
    r: &mut R,
    stop: &[String],
) -> Result<Expr, CapyError> {
    let _depth = DepthGuard::enter(&*r)?;
    let t = r.peek();
    // In argument and list position (`(f a-1)`, `[a-1]`) the lexer's split `-` is still the
    // literal's sign, as it was before `a-1` became subtraction in expressions.
    if let Some(n) = touching_number(r) {
        r.advance();
        r.advance();
        return number_literal(&format!("-{}", n.text));
    }
    match t.kind {
        TokenKind::Number => {
            r.advance();
            number_literal(&t.text)
        }
        TokenKind::Str | TokenKind::Template => {
            r.advance();
            Ok(Expr::Str(t.text.clone()))
        }
        TokenKind::Ident => {
            match t.text.as_str() {
                "true" => {
                    r.advance();
                    return Ok(Expr::Bool(true));
                }
                "false" => {
                    r.advance();
                    return Ok(Expr::Bool(false));
                }
                "null" => {
                    r.advance();
                    return Ok(Expr::Null);
                }
                _ => {}
            }
            r.advance();
            // `f(a, b)` with the `(` touching the name is a call OPERAND when an operator is on
            // either side of it, or it sits in another call's arguments: `n * fact(n - 1)` is a
            // tree with the call as the right child. A bare `f(x)` (a statement, a value, a
            // `case Config(cfg)` pattern) is left to the grammar rules that read it today.
            let open = r.peek();
            if open.kind == TokenKind::LParen
                && open.line == t.line
                && open.col == t.col + t.text.chars().count()
            {
                let after_name = r.save();
                let operand_position = OPERAND_POSITION.with(|c| c.get() > 0);
                if let Ok(call) = parse_touching_call(r, t.text.clone()) {
                    let operator_follows = binding_power(&r.peek()).is_some();
                    if operand_position || operator_follows {
                        return Ok(call);
                    }
                }
                r.restore(after_name);
            }
            // steps[0] is the root name; subsequent `.field` and `[expr]` steps
            // alternate freely so `context.rows[i].name[j]` parses.
            let mut steps: Vec<PathStep> = vec![PathStep::field(t.text.clone())];
            loop {
                let n = r.peek();
                if n.kind == TokenKind::Punct && n.text == "." {
                    r.advance();
                    let name = r.peek();
                    if name.kind != TokenKind::Ident {
                        return Err(CapyError::msg("expected identifier after ."));
                    }
                    r.advance();
                    steps.push(PathStep::field(name.text.clone()));
                    continue;
                }
                if n.kind == TokenKind::LBrack {
                    // Postfix index: `[expr]`. `[` is only a list literal when
                    // it's the FIRST token of a primary; here it follows an
                    // identifier path, so the two never collide.
                    r.advance();
                    let idx = parse_value(r, &[])?;
                    if r.peek().kind != TokenKind::RBrack {
                        return Err(CapyError::msg("expected ]"));
                    }
                    r.advance();
                    steps.push(PathStep::index(idx));
                    continue;
                }
                break;
            }
            Ok(Expr::Var(steps))
        }
        TokenKind::LParen => {
            // PLAN-2026-0002 R10 — `(` is the prefix-CALL form in this grammar
            // (`(upper n)`), so grouping has to be added without stealing it.
            //
            // Try to read a full expression; treat it as grouping only when it
            // consumes everything up to `)` AND is not a bare identifier. That
            // leaves `(upper n)` a call (the expression stops at `n`, before
            // `)`), and leaves `(foo)` a zero-arg call (a bare identifier), so
            // nothing that parses today changes. `(a + b)` and `(1 + 2)` — both
            // parse errors before this change — become grouping.
            let saved = r.save();
            r.advance();
            skip_newlines(r);
            if let Ok(inner) = parse_binary(r, stop, 0) {
                let is_bare_var = matches!(inner, Expr::Var(_));
                if !is_bare_var && r.peek().kind == TokenKind::RParen {
                    r.advance();
                    return Ok(inner);
                }
            }
            r.restore(saved);
            r.advance();
            skip_newlines(r);
            let name_tok = r.peek();
            if name_tok.kind != TokenKind::Ident {
                return Err(CapyError::msg("expected identifier inside ( )"));
            }
            r.advance();
            let mut name = vec![name_tok.text.clone()];
            while r.peek().kind == TokenKind::Punct && r.peek().text == "." {
                r.advance();
                let n = r.peek();
                if n.kind != TokenKind::Ident {
                    return Err(CapyError::msg("expected identifier after ."));
                }
                r.advance();
                name.push(n.text.clone());
            }
            let mut args: Vec<Expr> = Vec::new();
            while r.peek().kind != TokenKind::RParen {
                let p = r.peek();
                if (p.kind == TokenKind::Punct && p.text == ",") || p.kind == TokenKind::Newline {
                    r.advance();
                    continue;
                }
                args.push(parse_primary(r, &[])?);
            }
            r.advance();
            Ok(Expr::Call(CallExpr { name, args }))
        }
        TokenKind::LBrack => parse_list_lit(r),
        TokenKind::LBrace => parse_obj_lit(r),
        _ => Err(CapyError::msg(format!(
            "line {}: unexpected token {} in value",
            t.line,
            gofmt::quote(&t.text)
        ))),
    }
    .map_err(|e| {
        // `stop` is unused past this point in Go too; silence the parameter
        // without changing behaviour.
        let _ = stop;
        e
    })
}

/// Port of `parseListLit`.
fn parse_list_lit<R: TokReader + ?Sized>(r: &mut R) -> Result<Expr, CapyError> {
    r.advance();
    let mut items: Vec<Expr> = Vec::new();
    while r.peek().kind != TokenKind::RBrack {
        let p = r.peek();
        if (p.kind == TokenKind::Punct && p.text == ",") || p.kind == TokenKind::Newline {
            r.advance();
            continue;
        }
        items.push(parse_primary(r, &[])?);
    }
    r.advance();
    Ok(Expr::List(items))
}

/// Port of `parseObjLit`.
fn parse_obj_lit<R: TokReader + ?Sized>(r: &mut R) -> Result<Expr, CapyError> {
    r.advance();
    let mut keys: Vec<String> = Vec::new();
    let mut vals: Vec<Expr> = Vec::new();
    while r.peek().kind != TokenKind::RBrace {
        let p = r.peek();
        if (p.kind == TokenKind::Punct && p.text == ",") || p.kind == TokenKind::Newline {
            r.advance();
            continue;
        }
        let k_tok = r.peek();
        // Accept either a quoted string OR a bare identifier as a key.
        // `{name: "p", "age": 34}` is valid — same as `{"name": "p", …}`.
        if k_tok.kind != TokenKind::Str && k_tok.kind != TokenKind::Ident {
            return Err(CapyError::msg(format!(
                "line {}: object keys must be strings or identifiers",
                k_tok.line
            )));
        }
        r.advance();
        let nx = r.peek();
        if !(nx.kind == TokenKind::Punct && nx.text == ":") {
            return Err(CapyError::msg(format!("line {}: expected ':'", nx.line)));
        }
        r.advance();
        skip_newlines(r);
        let v = parse_primary(r, &[])?;
        keys.push(k_tok.text.clone());
        vals.push(v);
    }
    r.advance();
    Ok(Expr::Obj(ObjLit { keys, vals }))
}

/// Port of `skipNewlines`.
pub fn skip_newlines<R: TokReader + ?Sized>(r: &mut R) {
    while r.peek().kind == TokenKind::Newline {
        r.advance();
    }
}

/// A concrete [`TokReader`] over a token slice — used by the inner-DSL parser
/// and by tests.
pub struct SliceReader {
    pub toks: Vec<Token>,
    pub pos: usize,
}

impl SliceReader {
    pub fn new(toks: Vec<Token>) -> SliceReader {
        SliceReader { toks, pos: 0 }
    }

    fn eof_token(&self) -> Token {
        Token {
            kind: TokenKind::Eof,
            text: String::new(),
            line: 0,
            col: 0,
            width: 0,
        }
    }
}

impl TokReader for SliceReader {
    fn peek(&self) -> Token {
        self.toks.get(self.pos).cloned().unwrap_or_else(|| self.eof_token())
    }
    fn advance(&mut self) -> Token {
        let t = self.peek();
        if self.pos < self.toks.len() {
            self.pos += 1;
        }
        t
    }
    fn save(&self) -> usize {
        self.pos
    }
    fn restore(&mut self, p: usize) {
        self.pos = p;
    }
}
