//! Main window body, toolbar actions, menu, history drawer wiring, and
//! keyboard/numpad dispatch.

use std::sync::OnceLock;

use meridian_toolkit::prelude::*;

use crate::{Message, Tally, WINDOW_SIZE, expr::BinOp, tr, ui};

const HISTORY_MIN_WIDTH: f32 = 240.0;
const HISTORY_MAX_WIDTH: f32 = 300.0;
static SHORTCUT_SECTIONS: OnceLock<Vec<ShortcutSection>> = OnceLock::new();

impl App for Tally {
    type Message = Message;

    fn update(&mut self, message: Message) {
        let _ = self.apply(message);
    }

    fn update_changed(&mut self, message: Message) -> bool {
        self.apply(message)
    }

    fn body(&self, cx: &Context) -> Body<Message> {
        self.info_floating.set(cx.info_floating());
        let history_label = if self.history_open {
            tr!("action-hide-history")
        } else {
            tr!("action-show-history")
        };
        let page = Page::new(ui::calculator_page(self).on_key(handle_page_key))
            .action(
                icon_button("edit-copy-symbolic", tr!("action-copy")).on_press(Message::CopyResult),
            )
            .action(
                icon_button("document-open-recent-symbolic", history_label.clone())
                    .active(self.history_open)
                    .on_press(Message::ToggleHistory),
            );

        Body::page(page)
            .window_title(tr!("app-title"))
            .window_min_size(WINDOW_SIZE.0, WINDOW_SIZE.1)
            .window_max_size(WINDOW_SIZE.0, WINDOW_SIZE.1)
            .menu(self.menu())
            .info(ui::history_panel(self))
            .info_open(self.history_open, Message::ToggleHistory)
            .info_label(history_label)
            .info_width(HISTORY_MIN_WIDTH, HISTORY_MAX_WIDTH)
            .shortcuts(shortcut_sections())
            .shortcut("<Control>c", Message::CopyResult)
            .shortcut("<Control>v", Message::RequestPaste)
            .on_key(handle_window_key)
    }
}

impl Tally {
    fn menu(&self) -> Vec<Vec<MenuItem<Message>>> {
        let clipboard = vec![
            MenuItem::new(tr!("action-copy"), Message::CopyResult),
            MenuItem::new(tr!("action-paste"), Message::RequestPaste),
        ];
        if !self.calculator.has_history() {
            return vec![clipboard];
        }
        let history =
            vec![MenuItem::new(tr!("action-clear-history"), Message::ClearHistory).destructive()];
        vec![clipboard, history]
    }
}

/// Evaluates on Enter even when a keypad button holds focus from clicking,
/// while leaving toolbar buttons and history drawer rows free to activate on Enter.
fn handle_page_key(keystroke: &Keystroke) -> Option<Message> {
    if !keystroke.pressed || has_command_modifier(keystroke) {
        return None;
    }
    matches!(
        keystroke.keysym,
        Keysym::Return | Keysym::KP_Enter | Keysym::ISO_Enter
    )
    .then_some(Message::Evaluate)
}

fn handle_window_key(keystroke: &Keystroke) -> Option<Message> {
    if !keystroke.pressed || has_command_modifier(keystroke) {
        return None;
    }
    if let Some(digit) = digit_from_keysym(keystroke.keysym) {
        return Some(Message::Digit(digit));
    }
    action_from_keysym(keystroke.keysym)
}

const fn has_command_modifier(keystroke: &Keystroke) -> bool {
    keystroke.modifiers.control || keystroke.modifiers.alt || keystroke.modifiers.logo
}

const fn digit_from_keysym(sym: Keysym) -> Option<char> {
    match sym {
        Keysym::_0 | Keysym::KP_0 => Some('0'),
        Keysym::_1 | Keysym::KP_1 => Some('1'),
        Keysym::_2 | Keysym::KP_2 => Some('2'),
        Keysym::_3 | Keysym::KP_3 => Some('3'),
        Keysym::_4 | Keysym::KP_4 => Some('4'),
        Keysym::_5 | Keysym::KP_5 => Some('5'),
        Keysym::_6 | Keysym::KP_6 => Some('6'),
        Keysym::_7 | Keysym::KP_7 => Some('7'),
        Keysym::_8 | Keysym::KP_8 => Some('8'),
        Keysym::_9 | Keysym::KP_9 => Some('9'),
        _ => None,
    }
}

const fn action_from_keysym(sym: Keysym) -> Option<Message> {
    match sym {
        Keysym::period | Keysym::comma | Keysym::KP_Decimal | Keysym::KP_Separator => {
            Some(Message::Decimal)
        }
        Keysym::plus | Keysym::KP_Add => Some(Message::Operator(BinOp::Add)),
        Keysym::minus | Keysym::KP_Subtract => Some(Message::Operator(BinOp::Sub)),
        Keysym::asterisk | Keysym::KP_Multiply | Keysym::multiply => {
            Some(Message::Operator(BinOp::Mul))
        }
        Keysym::slash | Keysym::KP_Divide | Keysym::division => Some(Message::Operator(BinOp::Div)),
        Keysym::percent => Some(Message::Percent),
        Keysym::parenleft => Some(Message::OpenParen),
        Keysym::parenright => Some(Message::CloseParen),
        Keysym::Return
        | Keysym::KP_Enter
        | Keysym::ISO_Enter
        | Keysym::equal
        | Keysym::KP_Equal => Some(Message::Evaluate),
        Keysym::BackSpace => Some(Message::Backspace),
        Keysym::Delete | Keysym::KP_Delete => Some(Message::ClearEntry),
        Keysym::Escape => Some(Message::AllClear),
        _ => None,
    }
}

fn build_shortcut_sections() -> Vec<ShortcutSection> {
    vec![ShortcutSection {
        title: tr!("shortcut-section-calculator"),
        shortcuts: vec![
            (
                tr!("shortcut-evaluate"),
                vec![
                    "Return".to_owned(),
                    "KP_Enter".to_owned(),
                    "equal".to_owned(),
                ],
            ),
            (tr!("shortcut-backspace"), vec!["BackSpace".to_owned()]),
            (tr!("shortcut-clear-entry"), vec!["Delete".to_owned()]),
            (tr!("shortcut-all-clear"), vec!["Escape".to_owned()]),
            (tr!("shortcut-copy"), vec!["<Control>c".to_owned()]),
            (tr!("shortcut-paste"), vec!["<Control>v".to_owned()]),
            (tr!("shortcut-toggle-history"), vec!["F8".to_owned()]),
        ],
    }]
}

fn shortcut_sections() -> Vec<ShortcutSection> {
    SHORTCUT_SECTIONS
        .get_or_init(build_shortcut_sections)
        .clone()
}
