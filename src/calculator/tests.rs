use crate::{decimal::CalcError, expr::BinOp};

use super::{Calculator, MAX_HISTORY, PasteOutcome};

fn type_digits(calc: &mut Calculator, text: &str) {
    for ch in text.chars() {
        match ch {
            '0'..='9' => assert!(calc.input_digit(ch)),
            '.' => assert!(calc.input_decimal()),
            '+' => assert!(calc.input_operator(BinOp::Add)),
            '-' => assert!(calc.input_operator(BinOp::Sub)),
            '*' => assert!(calc.input_operator(BinOp::Mul)),
            '/' => assert!(calc.input_operator(BinOp::Div)),
            '(' => assert!(calc.input_open_paren()),
            ')' => assert!(calc.input_close_paren()),
            '%' => assert!(calc.input_percent()),
            other => panic!("unexpected char {other:?}"),
        }
    }
}

#[test]
fn basic_flow_live_preview_and_chaining() {
    let mut calc = Calculator::default();
    assert_eq!(calc.primary_display(), "0");
    assert_eq!(calc.preview_display(), None);

    type_digits(&mut calc, "0.1+0.2");
    assert_eq!(calc.primary_display(), "0.1 + 0.2");
    assert_eq!(calc.preview_display().as_deref(), Some("0.3"));

    assert!(calc.evaluate());
    assert_eq!(calc.primary_display(), "0.3");
    assert_eq!(calc.secondary_display().as_deref(), Some("0.1 + 0.2 ="));
    assert_eq!(calc.preview_display(), None);
    assert_eq!(calc.history().len(), 1);

    assert!(calc.input_operator(BinOp::Mul));
    type_digits(&mut calc, "10");
    assert_eq!(calc.primary_display(), "0.3 \u{00D7} 10");
    assert!(calc.evaluate());
    assert_eq!(calc.primary_display(), "3");
    assert_eq!(calc.history().len(), 2);

    assert!(calc.input_digit('7'));
    assert_eq!(calc.primary_display(), "7");
    assert_eq!(calc.secondary_display(), None);
}

#[test]
fn sign_toggle_round_trips_for_numbers_results_and_groups() {
    let mut calc = Calculator::default();
    type_digits(&mut calc, "42");
    assert!(calc.toggle_sign());
    assert_eq!(calc.primary_display(), "\u{2212}42");
    assert!(calc.toggle_sign());
    assert_eq!(calc.primary_display(), "42");

    type_digits(&mut calc, "+8");
    assert!(calc.toggle_sign());
    assert_eq!(calc.primary_display(), "42 \u{2212} 8");
    assert!(calc.toggle_sign());
    assert_eq!(calc.primary_display(), "42 + 8");

    assert!(calc.evaluate());
    assert_eq!(calc.primary_display(), "50");
    assert!(calc.toggle_sign());
    assert_eq!(calc.primary_display(), "\u{2212}50");
    assert_eq!(calc.copy_value(), "-50");
    assert!(calc.toggle_sign());
    assert_eq!(calc.primary_display(), "50");
}

#[test]
fn clear_entry_vs_all_clear_and_backspace() {
    let mut calc = Calculator::default();
    type_digits(&mut calc, "12+345");
    assert!(calc.backspace());
    assert_eq!(calc.primary_display(), "12 + 34");

    assert!(calc.clear_entry());
    assert_eq!(calc.primary_display(), "12 +");

    type_digits(&mut calc, "8");
    assert!(calc.evaluate());
    assert_eq!(calc.primary_display(), "20");

    assert!(calc.all_clear());
    assert_eq!(calc.primary_display(), "0");
    assert_eq!(calc.secondary_display(), None);
    assert!(!calc.all_clear());
    assert_eq!(calc.history().len(), 1);
}

#[test]
fn divide_by_zero_and_recovery_via_backspace() {
    let mut calc = Calculator::default();
    type_digits(&mut calc, "9/0");
    assert_eq!(calc.preview_display(), None);
    assert!(calc.evaluate());
    assert_eq!(calc.error(), Some(CalcError::DivisionByZero));

    assert!(calc.backspace());
    assert_eq!(calc.error(), None);
    assert_eq!(calc.primary_display(), "9 \u{00F7}");

    assert!(calc.input_digit('2'));
    assert!(calc.evaluate());
    assert_eq!(calc.primary_display(), "4.5");
}

#[test]
fn operator_replacement_and_leading_zeros() {
    let mut calc = Calculator::default();
    assert!(calc.input_digit('0'));
    assert!(!calc.input_digit('0'));
    assert!(calc.input_digit('5'));
    assert_eq!(calc.primary_display(), "5");

    assert!(calc.input_operator(BinOp::Add));
    assert!(calc.input_operator(BinOp::Mul));
    assert!(calc.input_operator(BinOp::Sub));
    type_digits(&mut calc, "2");
    assert_eq!(calc.primary_display(), "5 \u{00D7} \u{2212}2");
    assert!(calc.evaluate());
    assert_eq!(calc.primary_display(), "\u{2212}10");
}

#[test]
fn history_reuse_clear_undo_and_cap() {
    let mut calc = Calculator::default();
    for value in 1..=(MAX_HISTORY + 5) {
        assert!(calc.all_clear() || value == 1);
        type_digits(&mut calc, &format!("{value}+1"));
        assert!(calc.evaluate());
    }
    assert_eq!(calc.history().len(), MAX_HISTORY);
    let newest_id = calc.history()[0].id;
    assert_eq!(
        calc.history()[0].result_ascii,
        (MAX_HISTORY + 6).to_string()
    );

    assert!(calc.all_clear());
    type_digits(&mut calc, "10+");
    assert!(calc.reuse_history(newest_id));
    assert!(calc.evaluate());
    assert_eq!(calc.copy_value(), (MAX_HISTORY + 16).to_string());

    assert!(calc.clear_history());
    assert!(!calc.has_history());
    assert!(calc.undo_clear_history());
    assert_eq!(calc.history().len(), MAX_HISTORY);
}

#[test]
fn paste_handles_valid_empty_and_invalid_input() {
    let mut calc = Calculator::default();
    assert_eq!(calc.paste("   "), PasteOutcome::Empty);
    assert_eq!(calc.paste("not math"), PasteOutcome::Invalid);

    assert_eq!(calc.paste("2 \u{00D7} (3 + 4)"), PasteOutcome::Applied);
    assert_eq!(calc.primary_display(), "2 \u{00D7} (3 + 4)");
    assert_eq!(calc.copy_value(), "14");
    assert!(calc.evaluate());
    assert_eq!(calc.primary_display(), "14");

    assert!(calc.input_operator(BinOp::Add));
    assert_eq!(calc.paste("0,5"), PasteOutcome::Applied);
    assert!(calc.evaluate());
    assert_eq!(calc.primary_display(), "14.5");
}

#[test]
fn toggle_sign_on_parenthesized_percentage_stays_valid() {
    let mut calc = Calculator::default();
    assert!(calc.input_open_paren());
    type_digits(&mut calc, "1");
    assert!(calc.input_operator(BinOp::Add));
    type_digits(&mut calc, "2");
    assert!(calc.input_close_paren());
    assert!(calc.input_percent());
    assert!(calc.toggle_sign());
    assert_eq!(calc.primary_display(), "\u{2212}(1 + 2)%");
    assert!(calc.evaluate());
    assert_eq!(calc.primary_display(), "\u{2212}0.03");

    assert!(calc.all_clear());
    type_digits(&mut calc, "5");
    assert!(calc.input_operator(BinOp::Add));
    assert!(calc.input_open_paren());
    type_digits(&mut calc, "1");
    assert!(calc.input_operator(BinOp::Add));
    type_digits(&mut calc, "2");
    assert!(calc.input_close_paren());
    assert!(calc.input_percent());
    assert!(calc.toggle_sign());
    assert_eq!(calc.primary_display(), "5 \u{2212} (1 + 2)%");
    assert!(calc.toggle_sign());
    assert_eq!(calc.primary_display(), "5 + (1 + 2)%");
}
