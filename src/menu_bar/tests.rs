use meridian_toolkit::testing::AppDriver;

use crate::{Message, Tally, WINDOW_SIZE, about, expr::BinOp, tr};

fn driven_app() -> AppDriver<Tally> {
    AppDriver::with_about(
        about(),
        WINDOW_SIZE.0 as f32,
        WINDOW_SIZE.1 as f32,
        Tally::new,
    )
}

fn find_item(
    driver: &AppDriver<Tally>,
    menu_label: &str,
    item_label: &str,
) -> (u32, bool, bool, String, Option<String>) {
    let snapshot = driver.app_menu_snapshot().expect("global menu snapshot");
    let menu = snapshot
        .menus
        .iter()
        .find(|menu| menu.label == menu_label)
        .unwrap_or_else(|| panic!("menu {menu_label:?} missing"));
    let item = menu
        .items
        .iter()
        .find(|item| item.label == item_label)
        .unwrap_or_else(|| panic!("item {item_label:?} missing in {menu_label:?}"));
    (
        item.id,
        item.enabled,
        item.destructive,
        format!("{:?}", item.toggle),
        item.accelerator.clone(),
    )
}

#[test]
fn snapshot_publishes_app_menu_and_edit_view_top_menus() {
    let driver = driven_app();
    let snapshot = driver.app_menu_snapshot().expect("global menu snapshot");

    let headers: Vec<(&str, Option<char>)> = snapshot
        .menus
        .iter()
        .map(|menu| (menu.label.as_str(), menu.mnemonic))
        .collect();
    let expected = [
        (tr!("app-title"), None),
        (tr!("menu-edit"), Some('e')),
        (tr!("menu-view"), Some('v')),
    ];
    let expected_refs: Vec<(&str, Option<char>)> = expected
        .iter()
        .map(|(label, mnemonic)| (label.as_str(), *mnemonic))
        .collect();
    assert_eq!(headers, expected_refs);

    let app_labels: Vec<&str> = snapshot.menus[0]
        .items
        .iter()
        .filter(|item| !item.label.is_empty())
        .map(|item| item.label.as_str())
        .collect();
    assert_eq!(
        app_labels,
        vec!["About Calculator", "Keyboard Shortcuts", "Quit"]
    );
}

#[test]
fn initial_menu_items_expose_shortcuts_toggles_and_enablement() {
    let driver = driven_app();

    let (_, copy_enabled, _, _, copy_accel) =
        find_item(&driver, &tr!("menu-edit"), &tr!("action-copy"));
    assert!(copy_enabled);
    assert_eq!(copy_accel.as_deref(), Some("Ctrl+C"));

    let (_, paste_enabled, _, _, paste_accel) =
        find_item(&driver, &tr!("menu-edit"), &tr!("action-paste"));
    assert!(paste_enabled);
    assert_eq!(paste_accel.as_deref(), Some("Ctrl+V"));

    let (_, clear_entry_enabled, _, _, clear_entry_accel) =
        find_item(&driver, &tr!("menu-edit"), &tr!("key-clear"));
    assert!(!clear_entry_enabled);
    assert_eq!(clear_entry_accel.as_deref(), Some("Delete"));

    let (_, all_clear_enabled, _, _, all_clear_accel) =
        find_item(&driver, &tr!("menu-edit"), &tr!("key-all-clear"));
    assert!(!all_clear_enabled);
    assert_eq!(all_clear_accel.as_deref(), Some("Escape"));

    let (_, clear_hist_enabled, clear_hist_destructive, _, clear_hist_accel) =
        find_item(&driver, &tr!("menu-edit"), &tr!("action-clear-history"));
    assert!(!clear_hist_enabled);
    assert!(clear_hist_destructive);
    assert_eq!(clear_hist_accel, None);

    let (_, history_enabled, _, history_toggle, history_accel) =
        find_item(&driver, &tr!("menu-view"), &tr!("history-heading"));
    assert!(history_enabled);
    assert_eq!(history_toggle, "Checkbox(false)");
    assert_eq!(history_accel.as_deref(), Some("F8"));
}

#[test]
fn activating_edit_items_updates_expression_and_clipboard() {
    let mut driver = driven_app();
    driver.set_global_menu_active(true);

    for message in [
        Message::Digit('1'),
        Message::Digit('2'),
        Message::Operator(BinOp::Add),
        Message::Digit('3'),
        Message::Digit('0'),
    ] {
        driver.send(message);
    }

    assert!(find_item(&driver, &tr!("menu-edit"), &tr!("key-clear")).1);
    assert!(find_item(&driver, &tr!("menu-edit"), &tr!("key-all-clear")).1);

    let clear_entry_id = find_item(&driver, &tr!("menu-edit"), &tr!("key-clear")).0;
    assert!(driver.activate_global_menu_item(clear_entry_id));
    assert_eq!(driver.value_of("Expression").as_deref(), Some("12 +"));

    driver.send(Message::Digit('8'));
    driver.send(Message::Evaluate);
    assert_eq!(driver.value_of("Expression").as_deref(), Some("20"));

    let copy_id = find_item(&driver, &tr!("menu-edit"), &tr!("action-copy")).0;
    assert!(driver.activate_global_menu_item(copy_id));
    assert_eq!(driver.clipboard_text(), Some("20"));

    let all_clear_id = find_item(&driver, &tr!("menu-edit"), &tr!("key-all-clear")).0;
    assert!(driver.activate_global_menu_item(all_clear_id));
    assert_eq!(driver.value_of("Expression").as_deref(), Some("0"));
    assert!(!find_item(&driver, &tr!("menu-edit"), &tr!("key-clear")).1);
    assert!(!find_item(&driver, &tr!("menu-edit"), &tr!("key-all-clear")).1);

    driver.set_clipboard_text(Some("7 * 6"));
    let paste_id = find_item(&driver, &tr!("menu-edit"), &tr!("action-paste")).0;
    assert!(driver.activate_global_menu_item(paste_id));
    assert_eq!(
        driver.value_of("Expression").as_deref(),
        Some("7 \u{00D7} 6")
    );
}

#[test]
fn activating_history_menu_items_toggles_drawer_and_clears_history() {
    let mut driver = driven_app();
    driver.set_global_menu_active(true);
    assert!(!find_item(&driver, &tr!("menu-edit"), &tr!("action-clear-history")).1);

    driver.send(Message::Digit('6'));
    driver.send(Message::Operator(BinOp::Mul));
    driver.send(Message::Digit('7'));
    driver.send(Message::Evaluate);
    assert!(find_item(&driver, &tr!("menu-edit"), &tr!("action-clear-history")).1);

    let history_id = find_item(&driver, &tr!("menu-view"), &tr!("history-heading")).0;
    assert!(driver.activate_global_menu_item(history_id));
    assert!(driver.with(|app| app.history_open));
    assert_eq!(
        find_item(&driver, &tr!("menu-view"), &tr!("history-heading")).3,
        "Checkbox(true)"
    );

    let clear_hist_id = find_item(&driver, &tr!("menu-edit"), &tr!("action-clear-history")).0;
    assert!(driver.activate_global_menu_item(clear_hist_id));
    assert!(!driver.with(|app| app.calculator.has_history()));
    assert!(!find_item(&driver, &tr!("menu-edit"), &tr!("action-clear-history")).1);
}

#[test]
fn fallback_window_menu_folds_top_menus_when_inactive_and_stays_compact_when_active() {
    let mut driver = driven_app();

    let before = driver.texts();
    driver.press("Window Menu");
    let after = driver.texts();
    for expected in [tr!("action-paste"), tr!("menu-edit"), tr!("menu-view")] {
        let added = after.iter().filter(|t| *t == &expected).count()
            - before.iter().filter(|t| *t == &expected).count();
        assert_eq!(
            added, 1,
            "expected one {expected:?} entry in fallback window menu"
        );
    }
    let copy_added = after.iter().filter(|t| *t == &tr!("action-copy")).count()
        - before.iter().filter(|t| *t == &tr!("action-copy")).count();
    assert_eq!(copy_added, 0);

    driver.press(&tr!("menu-edit"));
    assert!(driver.shows(&tr!("key-all-clear")));
    driver.shortcut("Escape");

    driver.set_global_menu_active(true);
    driver.press("Window Menu");
    assert!(driver.shows(&tr!("action-paste")));
    assert!(!driver.shows(&tr!("menu-edit")));
    assert!(!driver.shows(&tr!("menu-view")));
}
