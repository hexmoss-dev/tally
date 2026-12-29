//! Interactive calculator state machine: expression editing, live preview,
//! evaluation, result chaining, clipboard handling, and undoable history.

use std::str::FromStr;

use crate::{
    decimal::{CalcError, Decimal},
    expr::{self, BinOp, MAX_EXPRESSION_CHARS, MAX_PAREN_DEPTH},
};

/// Bounded session history capacity so long sessions use fixed memory.
pub(crate) const MAX_HISTORY: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HistoryEntry {
    pub(crate) id: u64,
    pub(crate) display_expression: String,
    pub(crate) result_ascii: String,
    pub(crate) result_display: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PasteOutcome {
    Applied,
    Empty,
    Invalid,
}

#[derive(Debug, Default)]
pub(crate) struct Calculator {
    expression: String,
    evaluated_expression: Option<String>,
    result: Option<Decimal>,
    error: Option<CalcError>,
    history: Vec<HistoryEntry>,
    cleared_history: Option<Vec<HistoryEntry>>,
    next_history_id: u64,
}

impl Calculator {
    pub(crate) fn primary_display(&self) -> String {
        if let Some(res) = self.result {
            return res.format_display();
        }
        if self.expression.is_empty() {
            return "0".to_owned();
        }
        expr::format_display_expr(&self.expression)
    }

    pub(crate) fn secondary_display(&self) -> Option<String> {
        self.evaluated_expression
            .as_ref()
            .map(|text| format!("{text} ="))
    }

    pub(crate) fn preview_display(&self) -> Option<String> {
        if self.result.is_some() || self.error.is_some() {
            return None;
        }
        expr::evaluate_preview(&self.expression).map(Decimal::format_display)
    }

    pub(crate) const fn error(&self) -> Option<CalcError> {
        self.error
    }

    pub(crate) fn history(&self) -> &[HistoryEntry] {
        &self.history
    }

    pub(crate) const fn has_history(&self) -> bool {
        !self.history.is_empty()
    }

    pub(crate) const fn can_clear(&self) -> bool {
        !self.expression.is_empty()
            || self.evaluated_expression.is_some()
            || self.result.is_some()
            || self.error.is_some()
    }

    pub(crate) fn copy_value(&self) -> String {
        if let Some(res) = self.result {
            return res.format_ascii();
        }
        if let Some(preview) = expr::evaluate_preview(&self.expression) {
            return preview.format_ascii();
        }
        if self.expression.is_empty() {
            return "0".to_owned();
        }
        if let Ok(exact) = Decimal::from_str(&self.expression) {
            return exact.format_ascii();
        }
        self.expression.clone()
    }

    pub(crate) fn input_digit(&mut self, digit: char) -> bool {
        if !digit.is_ascii_digit() {
            return false;
        }
        if self.result.is_some() || self.error.is_some() {
            self.reset_active();
        }
        if self.expression.len() >= MAX_EXPRESSION_CHARS {
            return false;
        }
        let number_start = trailing_number_start(&self.expression);
        let current = &self.expression[number_start..];
        if current == "0" {
            if digit == '0' {
                return false;
            }
            self.expression.pop();
        }
        self.expression.push(digit);
        true
    }

    pub(crate) fn input_decimal(&mut self) -> bool {
        if self.result.is_some() || self.error.is_some() {
            self.reset_active();
            self.expression.push_str("0.");
            return true;
        }
        let number_start = trailing_number_start(&self.expression);
        let current = &self.expression[number_start..];
        if current.contains(['.', 'e', 'E']) {
            return false;
        }
        let needs_zero = current.is_empty();
        let addition = if needs_zero { "0." } else { "." };
        if self.expression.len() + addition.len() > MAX_EXPRESSION_CHARS {
            return false;
        }
        self.expression.push_str(addition);
        true
    }

    pub(crate) fn input_operator(&mut self, op: BinOp) -> bool {
        self.error = None;
        if let Some(res) = self.result.take() {
            self.evaluated_expression = None;
            self.expression = res.format_ascii();
            return self.push_checked(op.as_ascii());
        }
        if self.expression.is_empty() {
            if op == BinOp::Sub {
                self.expression.push('-');
            } else {
                self.expression.push('0');
                self.expression.push(op.as_ascii());
            }
            return true;
        }
        self.append_operator(op)
    }

    pub(crate) fn input_open_paren(&mut self) -> bool {
        if self.result.is_some() || self.error.is_some() {
            self.reset_active();
        }
        if expr::unmatched_open_parens(&self.expression) >= MAX_PAREN_DEPTH {
            return false;
        }
        self.push_checked('(')
    }

    pub(crate) fn input_close_paren(&mut self) -> bool {
        self.error = None;
        if self.result.is_some() {
            return false;
        }
        if expr::unmatched_open_parens(&self.expression) == 0 {
            return false;
        }
        if matches!(
            self.expression.chars().next_back(),
            None | Some('(' | '+' | '-' | '*' | '/')
        ) {
            return false;
        }
        self.push_checked(')')
    }

    pub(crate) fn input_percent(&mut self) -> bool {
        self.error = None;
        if let Some(res) = self.result.take() {
            self.evaluated_expression = None;
            self.expression = res.format_ascii();
            return self.push_checked('%');
        }
        if !matches!(
            self.expression.chars().next_back(),
            Some('0'..='9' | ')' | '%')
        ) {
            return false;
        }
        self.push_checked('%')
    }

    pub(crate) fn toggle_sign(&mut self) -> bool {
        self.error = None;
        if let Some(res) = self.result {
            if res.is_zero() {
                return false;
            }
            let negated = res.neg();
            self.result = Some(negated);
            self.expression = negated.format_ascii();
            self.evaluated_expression = None;
            return true;
        }
        if self.expression.is_empty() {
            self.expression.push('-');
            return true;
        }
        if self.expression == "-" {
            self.expression.clear();
            return true;
        }
        self.toggle_trailing_sign()
    }

    pub(crate) fn backspace(&mut self) -> bool {
        if self.error.take().is_some() {
            self.expression.pop();
            return true;
        }
        if self.result.is_some() {
            self.reset_active();
            return true;
        }
        self.expression.pop().is_some()
    }

    pub(crate) fn clear_entry(&mut self) -> bool {
        if self.result.is_some() || self.error.is_some() {
            self.reset_active();
            return true;
        }
        if self.expression.is_empty() {
            return false;
        }
        let start = trailing_entry_start(&self.expression);
        if start < self.expression.len() {
            self.expression.truncate(start);
        } else {
            self.expression.pop();
        }
        true
    }

    pub(crate) fn all_clear(&mut self) -> bool {
        if !self.can_clear() {
            return false;
        }
        self.reset_active();
        true
    }

    pub(crate) fn evaluate(&mut self) -> bool {
        if self.error.is_some() || self.result.is_some() || self.expression.is_empty() {
            return false;
        }
        match expr::evaluate(&self.expression) {
            Ok(value) => {
                let display_expr = expr::format_display_expr(&self.expression);
                let result_ascii = value.format_ascii();
                let result_display = value.format_display();
                if display_expr != result_display {
                    self.push_history(display_expr.clone(), result_ascii.clone(), result_display);
                }
                self.evaluated_expression = Some(display_expr);
                self.expression = result_ascii;
                self.result = Some(value);
                self.error = None;
                true
            }
            Err(err) => {
                self.error = Some(err);
                true
            }
        }
    }

    pub(crate) fn reuse_history(&mut self, id: u64) -> bool {
        let Some(entry) = self.history.iter().find(|entry| entry.id == id) else {
            return false;
        };
        let value = entry.result_ascii.clone();
        self.insert_text(&value)
    }

    pub(crate) fn clear_history(&mut self) -> bool {
        if self.history.is_empty() {
            return false;
        }
        self.cleared_history = Some(std::mem::take(&mut self.history));
        true
    }

    pub(crate) fn undo_clear_history(&mut self) -> bool {
        let Some(saved) = self.cleared_history.take() else {
            return false;
        };
        self.history = saved;
        true
    }

    pub(crate) fn paste(&mut self, text: &str) -> PasteOutcome {
        if text.trim().is_empty() {
            return PasteOutcome::Empty;
        }
        let Some(clean) = expr::sanitize_paste(text) else {
            return PasteOutcome::Invalid;
        };
        if self.insert_text(&clean) {
            PasteOutcome::Applied
        } else {
            PasteOutcome::Invalid
        }
    }

    fn reset_active(&mut self) {
        self.expression.clear();
        self.evaluated_expression = None;
        self.result = None;
        self.error = None;
    }

    fn push_checked(&mut self, ch: char) -> bool {
        if self.expression.len() >= MAX_EXPRESSION_CHARS {
            return false;
        }
        self.expression.push(ch);
        true
    }

    fn append_operator(&mut self, op: BinOp) -> bool {
        let last = self.expression.chars().next_back();
        if last == Some('(') {
            return op == BinOp::Sub && self.push_checked('-');
        }
        if matches!(last, Some('+' | '-' | '*' | '/')) {
            return self.replace_or_negate_operator(op);
        }
        self.push_checked(op.as_ascii())
    }

    fn replace_or_negate_operator(&mut self, op: BinOp) -> bool {
        if self.expression == "-" || self.expression.ends_with("(-") {
            if op == BinOp::Add {
                self.expression.pop();
                return true;
            }
            return false;
        }
        let last = self.expression.chars().next_back();
        if op == BinOp::Sub && matches!(last, Some('*' | '/')) {
            return self.push_checked('-');
        }
        if self.expression.ends_with("*-") || self.expression.ends_with("/-") {
            self.expression.truncate(self.expression.len() - 2);
            self.expression.push(op.as_ascii());
            return true;
        }
        if last == Some(op.as_ascii()) {
            return false;
        }
        self.expression.pop();
        self.expression.push(op.as_ascii());
        true
    }

    fn toggle_trailing_sign(&mut self) -> bool {
        let base = self.expression.trim_end_matches('%');
        if base.is_empty() {
            return false;
        }
        let target = if base.ends_with(')') {
            matching_open_paren(base)
        } else {
            let start = trailing_number_start(base);
            (start < base.len()).then_some(start)
        };
        let Some(index) = target else {
            return false;
        };
        self.flip_sign_at(index)
    }

    fn flip_sign_at(&mut self, index: usize) -> bool {
        if index == 0 {
            if self.expression.len() >= MAX_EXPRESSION_CHARS {
                return false;
            }
            self.expression.insert(0, '-');
            return true;
        }
        let prev_byte = self.expression.as_bytes()[index - 1];
        if prev_byte == b'-' {
            let before_minus = index
                .checked_sub(2)
                .map(|pos| self.expression.as_bytes()[pos]);
            if matches!(before_minus, None | Some(b'(' | b'+' | b'*' | b'/')) {
                self.expression.remove(index - 1);
            } else {
                self.expression.replace_range((index - 1)..index, "+");
            }
            return true;
        }
        if prev_byte == b'+' {
            self.expression.replace_range((index - 1)..index, "-");
            return true;
        }
        if self.expression.len() >= MAX_EXPRESSION_CHARS {
            return false;
        }
        self.expression.insert(index, '-');
        true
    }

    fn insert_text(&mut self, value: &str) -> bool {
        self.error = None;
        if self.expression.is_empty() || self.result.is_some() {
            if value.len() > MAX_EXPRESSION_CHARS {
                return false;
            }
            self.reset_active();
            self.expression.push_str(value);
            return true;
        }
        if matches!(
            self.expression.chars().next_back(),
            Some('+' | '-' | '*' | '/' | '(')
        ) {
            if self.expression.len() + value.len() > MAX_EXPRESSION_CHARS {
                return false;
            }
            self.expression.push_str(value);
            return true;
        }
        if value.len() > MAX_EXPRESSION_CHARS {
            return false;
        }
        self.expression.clear();
        self.expression.push_str(value);
        true
    }

    fn push_history(
        &mut self,
        display_expression: String,
        result_ascii: String,
        result_display: String,
    ) {
        self.next_history_id += 1;
        self.cleared_history = None;
        self.history.insert(
            0,
            HistoryEntry {
                id: self.next_history_id,
                display_expression,
                result_ascii,
                result_display,
            },
        );
        self.history.truncate(MAX_HISTORY);
    }
}

fn trailing_number_start(expr: &str) -> usize {
    let bytes = expr.as_bytes();
    let mut idx = bytes.len();
    while idx > 0 {
        let byte = bytes[idx - 1];
        if byte.is_ascii_digit() || byte == b'.' {
            idx -= 1;
        } else if matches!(byte, b'+' | b'-') && idx >= 2 && matches!(bytes[idx - 2], b'e' | b'E') {
            idx -= 2;
        } else if matches!(byte, b'e' | b'E') {
            idx -= 1;
        } else {
            break;
        }
    }
    idx
}

fn trailing_entry_start(expr: &str) -> usize {
    let without_percent = expr.trim_end_matches('%');
    trailing_number_start(without_percent)
}

fn matching_open_paren(expr: &str) -> Option<usize> {
    let mut depth = 0_usize;
    for (idx, ch) in expr.char_indices().rev() {
        if ch == ')' {
            depth += 1;
        } else if ch == '(' {
            depth -= 1;
            if depth == 0 {
                return Some(idx);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests;
