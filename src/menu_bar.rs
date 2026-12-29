//! Global menu bar definition for Tally, published over
//! `meridian-app-menu-v1` and folded into the in-window menu when no panel
//! host is active.

use meridian_toolkit::{MenuItem, TopMenu};

use crate::{Message, Tally, tr};

pub(crate) fn build(app: &Tally) -> Vec<TopMenu<Message>> {
    vec![edit_menu(app), view_menu(app)]
}

pub(crate) fn toolbar_menu(app: &Tally) -> Vec<Vec<MenuItem<Message>>> {
    let quick = vec![MenuItem::new(tr!("action-paste"), Message::RequestPaste)];
    if !app.calculator.has_history() {
        return vec![quick];
    }
    vec![
        quick,
        vec![MenuItem::new(tr!("action-clear-history"), Message::ClearHistory).destructive()],
    ]
}

fn edit_menu(app: &Tally) -> TopMenu<Message> {
    let can_clear = app.calculator.can_clear();
    TopMenu::new(
        tr!("menu-edit"),
        [
            vec![
                MenuItem::new(tr!("action-copy"), Message::CopyResult).shortcut("<Control>c"),
                MenuItem::new(tr!("action-paste"), Message::RequestPaste).shortcut("<Control>v"),
            ],
            vec![
                MenuItem::new(tr!("key-clear"), Message::ClearEntry)
                    .shortcut("Delete")
                    .enabled(can_clear),
                MenuItem::new(tr!("key-all-clear"), Message::AllClear)
                    .shortcut("Escape")
                    .enabled(can_clear),
            ],
            vec![
                MenuItem::new(tr!("action-clear-history"), Message::ClearHistory)
                    .enabled(app.calculator.has_history())
                    .destructive(),
            ],
        ],
    )
    .mnemonic('e')
}

fn view_menu(app: &Tally) -> TopMenu<Message> {
    TopMenu::new(
        tr!("menu-view"),
        [vec![
            MenuItem::new(tr!("history-heading"), Message::ToggleHistory)
                .checked(app.history_open)
                .shortcut("F8"),
        ]],
    )
    .mnemonic('v')
}

#[cfg(test)]
mod tests;
