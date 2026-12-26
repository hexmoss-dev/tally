//! Arithmetic expression tokenizer, recursive-descent parser, evaluator,
//! clipboard sanitizer, and typographic display formatter.

use std::str::FromStr;

use crate::decimal::{CalcError, Decimal};

/// Upper bound on expression length so untrusted paste input stays bounded.
pub(crate) const MAX_EXPRESSION_CHARS: usize = 256;
/// Upper bound on parenthesis nesting depth to prevent deep recursion.
pub(crate) const MAX_PAREN_DEPTH: usize = 64;

const MINUS_SIGN: char = '\u{2212}';
const MULTIPLY_SIGN: char = '\u{00D7}';
const DIVIDE_SIGN: char = '\u{00F7}';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

impl BinOp {
    pub(crate) const fn as_ascii(self) -> char {
        match self {
            Self::Add => '+',
            Self::Sub => '-',
            Self::Mul => '*',
            Self::Div => '/',
        }
    }

    pub(crate) const fn as_display(self) -> char {
        match self {
            Self::Add => '+',
            Self::Sub => MINUS_SIGN,
            Self::Mul => MULTIPLY_SIGN,
            Self::Div => DIVIDE_SIGN,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token {
    Number(Decimal),
    Op(BinOp),
    Percent,
    LParen,
    RParen,
}

#[derive(Debug, Clone, Copy)]
struct Evaluated {
    value: Decimal,
    is_percent: bool,
}

pub(crate) fn evaluate(input: &str) -> Result<Decimal, CalcError> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Err(CalcError::InvalidExpression);
    }
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        depth: 0,
    };
    let result = parser.parse_expr()?;
    if let Some(extra) = parser.peek() {
        return Err(if extra == Token::RParen {
            CalcError::MismatchedParentheses
        } else {
            CalcError::InvalidExpression
        });
    }
    Ok(result.value)
}

/// Evaluates an in-progress expression for the live preview line, auto-closing
/// open parentheses and suppressing errors or bare single-number echoes.
pub(crate) fn evaluate_preview(input: &str) -> Option<Decimal> {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_EXPRESSION_CHARS {
        return None;
    }
    let mut closed = trimmed.to_owned();
    let open = unmatched_open_parens(&closed);
    for _ in 0..open {
        closed.push(')');
    }
    let tokens = tokenize(&closed).ok()?;
    if !has_operation(&tokens) {
        return None;
    }
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        depth: 0,
    };
    let result = parser.parse_expr().ok()?;
    parser.peek().is_none().then_some(result.value)
}

pub(crate) fn unmatched_open_parens(input: &str) -> usize {
    let mut depth = 0_usize;
    for ch in input.chars() {
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth = depth.saturating_sub(1);
        }
    }
    depth
}

/// Formats an ASCII expression with typographic operators and even spacing.
pub(crate) fn format_display_expr(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    let mut prev: Option<char> = None;
    for ch in input.chars() {
        if ch.is_whitespace() {
            continue;
        }
        let in_exponent = matches!(prev, Some('e' | 'E'));
        match ch {
            '+' if in_exponent => out.push('+'),
            '-' | MINUS_SIGN if in_exponent => out.push(MINUS_SIGN),
            '-' | MINUS_SIGN if is_unary_position(prev) => out.push(MINUS_SIGN),
            '+' => out.push_str(" + "),
            '-' | MINUS_SIGN => {
                out.push(' ');
                out.push(MINUS_SIGN);
                out.push(' ');
            }
            '*' | MULTIPLY_SIGN => {
                out.push(' ');
                out.push(MULTIPLY_SIGN);
                out.push(' ');
            }
            '/' | DIVIDE_SIGN => {
                out.push(' ');
                out.push(DIVIDE_SIGN);
                out.push(' ');
            }
            other => out.push(other),
        }
        prev = Some(ch);
    }
    out.trim_end().to_owned()
}

/// Caps raw clipboard text scanned by `sanitize_paste` (256 expression chars plus separators).
const MAX_PASTE_BYTES: usize = 4096;

/// Normalizes clipboard text into a clean ASCII expression if it parses and
/// evaluates without error; returns `None` for non-expressions.
pub(crate) fn sanitize_paste(input: &str) -> Option<String> {
    if input.len() > MAX_PASTE_BYTES {
        return None;
    }
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let comma_is_grouping = commas_are_grouping(trimmed);
    let mut clean = String::with_capacity(trimmed.len().min(MAX_EXPRESSION_CHARS));
    for ch in trimmed.chars() {
        if ch.is_whitespace() || matches!(ch, '\u{00A0}' | '\u{2009}' | '\u{202F}' | '_') {
            continue;
        }
        let mapped = match ch {
            '0'..='9' | '.' | '+' | '-' | '*' | '/' | '%' | '(' | ')' | 'e' | 'E' => ch,
            MINUS_SIGN | '\u{2013}' | '\u{2014}' => '-',
            MULTIPLY_SIGN | '\u{00B7}' | '\u{2219}' => '*',
            DIVIDE_SIGN | '\u{2236}' => '/',
            ',' if comma_is_grouping => continue,
            ',' => '.',
            _ => return None,
        };
        if clean.len() >= MAX_EXPRESSION_CHARS {
            return None;
        }
        clean.push(mapped);
    }
    if clean.is_empty() {
        return None;
    }
    evaluate(&clean).ok()?;
    Some(clean)
}

fn is_unary_position(prev: Option<char>) -> bool {
    matches!(
        prev,
        None | Some('(' | '+' | '-' | MINUS_SIGN | '*' | MULTIPLY_SIGN | '/' | DIVIDE_SIGN)
    )
}

fn has_operation(tokens: &[Token]) -> bool {
    !matches!(
        tokens,
        [] | [Token::Number(_)] | [Token::Op(BinOp::Sub | BinOp::Add), Token::Number(_)]
    )
}

fn commas_are_grouping(text: &str) -> bool {
    if !text.contains(',') {
        return false;
    }
    if text.contains('.') {
        return true;
    }
    let mut saw_group = false;
    for chunk in text.split(|ch: char| !(ch.is_ascii_digit() || ch == ',')) {
        if !chunk.contains(',') {
            continue;
        }
        let mut parts = chunk.split(',');
        let Some(first) = parts.next() else {
            continue;
        };
        if first.is_empty() || first.len() > 3 {
            return false;
        }
        let mut rest_count = 0_usize;
        for part in parts {
            if part.len() != 3 {
                return false;
            }
            rest_count += 1;
        }
        if rest_count < 2 {
            return false;
        }
        saw_group = true;
    }
    saw_group
}

fn tokenize(input: &str) -> Result<Vec<Token>, CalcError> {
    if input.chars().count() > MAX_EXPRESSION_CHARS {
        return Err(CalcError::InvalidExpression);
    }
    let bytes = input.as_bytes();
    let mut idx = 0;
    let mut tokens = Vec::new();
    while idx < bytes.len() {
        let ch = input[idx..]
            .chars()
            .next()
            .ok_or(CalcError::InvalidExpression)?;
        if ch.is_whitespace() {
            idx += ch.len_utf8();
            continue;
        }
        if ch.is_ascii_digit() || ch == '.' {
            let (number, next) = scan_number(input, idx)?;
            tokens.push(Token::Number(number));
            idx = next;
            continue;
        }
        let token = match ch {
            '+' => Token::Op(BinOp::Add),
            '-' | MINUS_SIGN => Token::Op(BinOp::Sub),
            '*' | MULTIPLY_SIGN => Token::Op(BinOp::Mul),
            '/' | DIVIDE_SIGN => Token::Op(BinOp::Div),
            '%' => Token::Percent,
            '(' => Token::LParen,
            ')' => Token::RParen,
            _ => return Err(CalcError::InvalidExpression),
        };
        tokens.push(token);
        idx += ch.len_utf8();
    }
    Ok(tokens)
}

fn scan_number(input: &str, start: usize) -> Result<(Decimal, usize), CalcError> {
    let bytes = input.as_bytes();
    let mut end = start;
    let mut saw_dot = false;
    while end < bytes.len() {
        let byte = bytes[end];
        if byte.is_ascii_digit() {
            end += 1;
        } else if byte == b'.' && !saw_dot {
            saw_dot = true;
            end += 1;
        } else {
            break;
        }
    }
    if end < bytes.len() && matches!(bytes[end], b'e' | b'E') {
        let mut exp_end = end + 1;
        if exp_end < bytes.len() && matches!(bytes[exp_end], b'+' | b'-') {
            exp_end += 1;
        } else if input[exp_end..].starts_with(MINUS_SIGN) {
            exp_end += MINUS_SIGN.len_utf8();
        }
        let digits_start = exp_end;
        while exp_end < bytes.len() && bytes[exp_end].is_ascii_digit() {
            exp_end += 1;
        }
        if exp_end == digits_start {
            return Err(CalcError::InvalidExpression);
        }
        end = exp_end;
    }
    let number = Decimal::from_str(&input[start..end])?;
    Ok((number, end))
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    depth: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.peek()?;
        self.pos += 1;
        Some(token)
    }

    fn parse_expr(&mut self) -> Result<Evaluated, CalcError> {
        let mut lhs = self.parse_term()?;
        while let Some(Token::Op(op @ (BinOp::Add | BinOp::Sub))) = self.peek() {
            self.next();
            let rhs = self.parse_term()?;
            let effective = if rhs.is_percent && !lhs.is_percent {
                lhs.value.checked_mul(rhs.value)?
            } else {
                rhs.value
            };
            let value = match op {
                BinOp::Add => lhs.value.checked_add(effective)?,
                BinOp::Sub => lhs.value.checked_sub(effective)?,
                BinOp::Mul | BinOp::Div => unreachable!(),
            };
            lhs = Evaluated {
                value,
                is_percent: lhs.is_percent && rhs.is_percent,
            };
        }
        Ok(lhs)
    }

    fn parse_term(&mut self) -> Result<Evaluated, CalcError> {
        let mut lhs = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Some(Token::Op(op @ (BinOp::Mul | BinOp::Div))) => {
                    self.next();
                    op
                }
                Some(Token::LParen | Token::Number(_)) => BinOp::Mul,
                _ => break,
            };
            let rhs = self.parse_unary()?;
            let value = match op {
                BinOp::Mul => lhs.value.checked_mul(rhs.value)?,
                BinOp::Div => lhs.value.checked_div(rhs.value)?,
                BinOp::Add | BinOp::Sub => unreachable!(),
            };
            lhs = Evaluated {
                value,
                is_percent: false,
            };
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Evaluated, CalcError> {
        match self.peek() {
            Some(Token::Op(BinOp::Add)) => {
                self.next();
                self.parse_unary()
            }
            Some(Token::Op(BinOp::Sub)) => {
                self.next();
                let operand = self.parse_unary()?;
                Ok(Evaluated {
                    value: operand.value.neg(),
                    is_percent: operand.is_percent,
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Evaluated, CalcError> {
        let (mut value, parenthesized) = self.parse_primary()?;
        let mut saw_percent = false;
        while self.peek() == Some(Token::Percent) {
            self.next();
            value = value.checked_div(Decimal::HUNDRED)?;
            saw_percent = true;
        }
        Ok(Evaluated {
            value,
            is_percent: saw_percent && !parenthesized,
        })
    }

    fn parse_primary(&mut self) -> Result<(Decimal, bool), CalcError> {
        match self.next() {
            Some(Token::Number(number)) => Ok((number, false)),
            Some(Token::LParen) => {
                self.depth += 1;
                if self.depth > MAX_PAREN_DEPTH {
                    return Err(CalcError::InvalidExpression);
                }
                let inner = self.parse_expr()?;
                self.depth -= 1;
                if self.next() != Some(Token::RParen) {
                    return Err(CalcError::MismatchedParentheses);
                }
                Ok((inner.value, true))
            }
            Some(Token::RParen) if self.depth == 0 => Err(CalcError::MismatchedParentheses),
            _ => Err(CalcError::InvalidExpression),
        }
    }
}

#[cfg(test)]
mod tests;
