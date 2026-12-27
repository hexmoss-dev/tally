//! End-to-end UI tests exercising Tally through `AppDriver`.

use meridian_toolkit::testing::AppDriver;

use crate::{DEFAULT_WINDOW_SIZE, Message, Tally, expr::BinOp};

fn compact_driver() -> AppDriver<Tally> {
    AppDriver::with_size(
        DEFAULT_WINDOW_SIZE.0 as f32,
        DEFAULT_WINDOW_SIZE.1 as f32,
        Tally::new,
    )
}

fn narrow_driver() -> AppDriver<Tally> {
    AppDriver::with_size(360.0, 640.0, Tally::new)
}

fn wide_driver() -> AppDriver<Tally> {
    AppDriver::with_size(800.0, 600.0, Tally::new)
}

#[test]
fn keypad_decimal_arithmetic_and_live_preview() {
    let mut app = compact_driver();
    assert_eq!(app.value_of("Expression").as_deref(), Some("0"));

    app.press("0");
    app.press("Decimal Point");
    app.press("1");
    app.press("Add");
    app.press("0");
    app.press("Decimal Point");
    app.press("2");

    assert_eq!(app.value_of("Expression").as_deref(), Some("0.1 + 0.2"));
    assert_eq!(app.value_of("Preview").as_deref(), Some("0.3"));

    app.press("Equals");
    assert_eq!(app.value_of("Expression").as_deref(), Some("0.3"));
    assert!(app.shows("0.1 + 0.2 ="));
}

#[test]
fn keypad_precedence_parentheses_percent_and_sign_toggle() {
    let mut app = compact_driver();

    app.press("Open Parenthesis");
    app.press("2");
    app.press("Add");
    app.press("3");
    app.press("Close Parenthesis");
    app.press("Multiply");
    app.press("4");
    app.press("Equals");
    assert_eq!(app.value_of("Expression").as_deref(), Some("20"));

    app.press("Add");
    app.press("1");
    app.press("0");
    app.press("Percent");
    app.press("Equals");
    assert_eq!(app.value_of("Expression").as_deref(), Some("22"));

    app.press("Toggle Sign");
    assert_eq!(app.value_of("Expression").as_deref(), Some("\u{2212}22"));
    app.press("Toggle Sign");
    assert_eq!(app.value_of("Expression").as_deref(), Some("22"));
}

#[test]
fn keypad_clear_entry_all_clear_and_backspace() {
    let mut app = compact_driver();

    app.press("1");
    app.press("2");
    app.press("Add");
    app.press("3");
    app.press("4");
    app.press("Backspace");
    assert_eq!(app.value_of("Expression").as_deref(), Some("12 + 3"));

    app.press("Clear Entry");
    assert_eq!(app.value_of("Expression").as_deref(), Some("12 +"));

    app.press("8");
    app.press("Equals");
    assert_eq!(app.value_of("Expression").as_deref(), Some("20"));

    app.press("All Clear");
    assert_eq!(app.value_of("Expression").as_deref(), Some("0"));
}

#[test]
fn divide_by_zero_and_unmatched_parens_show_errors() {
    let mut app = compact_driver();

    app.press("9");
    app.press("Divide");
    app.press("0");
    app.press("Equals");
    assert!(app.shows("Cannot divide by zero"));

    app.press("Backspace");
    app.press("3");
    app.press("Equals");
    assert_eq!(app.value_of("Expression").as_deref(), Some("3"));

    app.press("Open Parenthesis");
    app.press("4");
    app.press("Add");
    app.press("5");
    app.press("Equals");
    assert!(app.shows("Unmatched parentheses"));

    app.press("Close Parenthesis");
    app.press("Equals");
    assert_eq!(app.value_of("Expression").as_deref(), Some("9"));

    app.set_clipboard_text(Some("1e200"));
    app.shortcut("<Control>v");
    app.press("Multiply");
    app.shortcut("<Control>v");
    app.press("Equals");
    assert!(app.shows("Result out of range"));
}

#[test]
fn keyboard_and_numpad_input_including_enter_after_button_focus() {
    let mut app = compact_driver();

    app.press("7");
    app.shortcut("plus");
    app.shortcut("KP_5");
    app.focus("7");
    app.shortcut("Return");
    assert_eq!(app.value_of("Expression").as_deref(), Some("12"));

    app.shortcut("KP_Multiply");
    app.shortcut("2");
    app.shortcut("comma");
    app.shortcut("5");
    app.shortcut("KP_Enter");
    assert_eq!(app.value_of("Expression").as_deref(), Some("30"));

    app.shortcut("BackSpace");
    assert_eq!(app.value_of("Expression").as_deref(), Some("0"));

    app.shortcut("9");
    app.shortcut("minus");
    app.shortcut("4");
    app.shortcut("Delete");
    assert_eq!(app.value_of("Expression").as_deref(), Some("9 \u{2212}"));

    app.shortcut("Escape");
    assert_eq!(app.value_of("Expression").as_deref(), Some("0"));
}

#[test]
fn clipboard_copy_and_paste_including_invalid_paste_toast() {
    let mut app = compact_driver();

    app.shortcut("5");
    app.shortcut("minus");
    app.shortcut("8");
    app.shortcut("Return");
    assert_eq!(app.value_of("Expression").as_deref(), Some("\u{2212}3"));

    app.shortcut("<Control>c");
    assert_eq!(app.clipboard_text(), Some("-3"));
    assert!(app.shows("Result copied"));

    app.set_clipboard_text(Some("2 \u{00D7} (3 + 4)"));
    app.shortcut("<Control>v");
    assert_eq!(
        app.value_of("Expression").as_deref(),
        Some("2 \u{00D7} (3 + 4)")
    );
    app.shortcut("equal");
    assert_eq!(app.value_of("Expression").as_deref(), Some("14"));

    app.set_clipboard_text(Some("not an expression"));
    app.shortcut("<Control>v");
    assert!(app.shows("Clipboard does not contain a valid expression"));
    assert_eq!(app.value_of("Expression").as_deref(), Some("14"));

    app.set_clipboard_text(Some("   "));
    app.shortcut("<Control>v");
    assert!(app.shows("Nothing to paste"));
}

#[test]
fn history_sidebar_reuse_and_undoable_clear_on_wide_and_narrow_windows() {
    let mut wide = wide_driver();
    wide.shortcut("6");
    wide.shortcut("asterisk");
    wide.shortcut("7");
    wide.shortcut("Return");
    assert_eq!(wide.value_of("Expression").as_deref(), Some("42"));

    wide.shortcut("F8");
    assert!(wide.with(|app| app.history_open));
    assert!(wide.shows("1 calculation"));

    wide.press("All Clear");
    wide.press("Reuse 42 from 6 \u{00D7} 7");
    assert_eq!(wide.value_of("Expression").as_deref(), Some("42"));
    assert!(wide.with(|app| app.history_open));

    wide.press("Clear History");
    assert!(wide.shows("History cleared"));
    assert!(wide.shows("No History Yet"));
    wide.press("Undo");
    assert!(wide.shows("1 calculation"));

    let mut narrow = narrow_driver();
    narrow.shortcut("8");
    narrow.shortcut("plus");
    narrow.shortcut("2");
    narrow.shortcut("Return");
    narrow.press("Show History");
    assert!(narrow.with(|app| app.history_open));

    narrow.press("Reuse 10 from 8 + 2");
    assert_eq!(narrow.value_of("Expression").as_deref(), Some("10"));
    assert!(!narrow.with(|app| app.history_open));

    narrow.shortcut("plus");
    narrow.shortcut("5");
    narrow.press("Show History");
    assert!(narrow.with(|app| app.history_open));
    narrow.shortcut("Escape");
    assert!(!narrow.with(|app| app.history_open));
    assert_eq!(narrow.value_of("Expression").as_deref(), Some("10 + 5"));
}

#[test]
fn history_card_hugs_entries_instead_of_stretching_to_panel_height() {
    let mut wide = wide_driver();
    wide.shortcut("6");
    wide.shortcut("asterisk");
    wide.shortcut("7");
    wide.shortcut("Return");
    wide.shortcut("F8");

    let card = wide
        .drawn_background_of_key("history-list")
        .expect("history card background");
    assert!(
        card.rect.height < 140.0,
        "single-entry history card should hug its row, got height {}",
        card.rect.height
    );
}

#[test]
fn noop_messages_leave_display_revision_unchanged() {
    let mut app = compact_driver();
    assert_eq!(app.with(|tally| tally.display_revision), 0);
    app.send(Message::AllClear);
    app.send(Message::Backspace);
    app.send(Message::Evaluate);
    app.send(Message::CloseParen);
    assert_eq!(app.with(|tally| tally.display_revision), 0);

    app.send(Message::Digit('5'));
    app.send(Message::Operator(BinOp::Add));
    let rev = app.with(|tally| tally.display_revision);
    assert_eq!(rev, 2);
    app.send(Message::Operator(BinOp::Add));
    assert_eq!(app.with(|tally| tally.display_revision), rev);
}

#[test]
fn keypad_and_history_panel_stay_memoized_across_typing_and_rebuild_on_history_changes() {
    let mut app = wide_driver();
    for step in 1..=5_u8 {
        app.send(Message::Digit((b'0' + step) as char));
        app.send(Message::Operator(BinOp::Add));
        app.send(Message::Digit('1'));
        app.send(Message::Evaluate);
    }

    assert_eq!(app.with(|tally| tally.keypad_builds.get()), 1);
    let history_builds_before = app.with(|tally| tally.history_builds.get());
    let history_rev_before = app.with(|tally| tally.history_revision);
    assert_eq!(history_rev_before, 5);

    for message in [
        Message::Digit('9'),
        Message::Digit('8'),
        Message::Operator(BinOp::Mul),
        Message::Digit('7'),
        Message::Decimal,
        Message::Digit('5'),
        Message::Backspace,
        Message::ToggleSign,
        Message::Percent,
    ] {
        app.send(message);
    }

    assert_eq!(
        app.with(|tally| tally.keypad_builds.get()),
        1,
        "keypad subtree must not rebuild across typing"
    );
    assert_eq!(
        app.with(|tally| tally.history_builds.get()),
        history_builds_before,
        "closed history panel must not rebuild across expression keystrokes"
    );
    assert_eq!(app.with(|tally| tally.history_revision), history_rev_before);

    app.send(Message::ToggleHistory);
    let builds_open = app.with(|tally| tally.history_builds.get());
    for message in [
        Message::Digit('4'),
        Message::Operator(BinOp::Sub),
        Message::Digit('2'),
        Message::Backspace,
    ] {
        app.send(message);
    }
    assert_eq!(
        app.with(|tally| tally.history_builds.get()),
        builds_open,
        "open history panel must not rebuild across expression keystrokes"
    );

    app.send(Message::ClearHistory);
    assert_eq!(
        app.with(|tally| tally.history_revision),
        history_rev_before + 1
    );
    assert_eq!(
        app.with(|tally| tally.history_builds.get()),
        builds_open + 1
    );

    app.send(Message::UndoClearHistory);
    assert_eq!(
        app.with(|tally| tally.history_revision),
        history_rev_before + 2
    );
    assert_eq!(
        app.with(|tally| tally.history_builds.get()),
        builds_open + 2
    );
    assert_eq!(app.with(|tally| tally.keypad_builds.get()), 1);
}
