//! Tally: desktop calculator with exact base-10 arithmetic, live preview,
//! full keyboard and clipboard support, and toggleable session history.

mod calculator;
mod decimal;
mod expr;
mod i18n;
mod ui;
mod view;

use std::{cell::Cell, process::ExitCode};

use meridian_toolkit::prelude::*;

use crate::{
    calculator::{Calculator, PasteOutcome},
    expr::BinOp,
};

pub(crate) const ID: &str = "org.hexmoss.Tally";
pub(crate) const DEFAULT_WINDOW_SIZE: (u32, u32) = (380, 580);
pub(crate) const MIN_WINDOW_SIZE: (u32, u32) = (340, 520);

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::builder()
                .with_default_directive(tracing_subscriber::filter::LevelFilter::WARN.into())
                .from_env_lossy(),
        )
        .with_writer(std::io::stderr)
        .init();

    let translators = tr!("translator-credits");
    let translators = if translators == "translator-credits" {
        String::new()
    } else {
        translators
    };
    let about = About::default()
        .icon(ID)
        .version(env!("CARGO_PKG_VERSION"))
        .website("https://github.com/hexmoss-dev/tally")
        .issues("https://github.com/hexmoss-dev/tally/issues")
        .license("GPL-3.0-or-later")
        .copyright("© sachesi")
        .comments(tr!("about-summary"))
        .translators(translators);

    Program::new(ID)
        .name(tr!("app-title"))
        .size(DEFAULT_WINDOW_SIZE.0, DEFAULT_WINDOW_SIZE.1)
        .min_size(MIN_WINDOW_SIZE.0, MIN_WINDOW_SIZE.1)
        .about(about)
        .run(Tally::new)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Message {
    Digit(char),
    Decimal,
    Operator(BinOp),
    OpenParen,
    CloseParen,
    Percent,
    ToggleSign,
    Backspace,
    ClearEntry,
    AllClear,
    Evaluate,
    CopyResult,
    RequestPaste,
    Pasted(Option<String>),
    ToggleHistory,
    ReuseHistory(u64),
    ClearHistory,
    UndoClearHistory,
}

pub(crate) struct Tally {
    sender: Sender<Message>,
    pub(crate) calculator: Calculator,
    pub(crate) history_open: bool,
    pub(crate) info_floating: Cell<bool>,
    pub(crate) display_revision: u64,
}

impl Tally {
    pub(crate) fn new(sender: Sender<Message>) -> Self {
        Self {
            sender,
            calculator: Calculator::default(),
            history_open: false,
            info_floating: Cell::new(false),
            display_revision: 0,
        }
    }

    pub(crate) fn apply(&mut self, message: Message) -> bool {
        match message {
            Message::Digit(digit) => self.edit(|calc| calc.input_digit(digit)),
            Message::Decimal => self.edit(Calculator::input_decimal),
            Message::Operator(op) => self.edit(|calc| calc.input_operator(op)),
            Message::OpenParen => self.edit(Calculator::input_open_paren),
            Message::CloseParen => self.edit(Calculator::input_close_paren),
            Message::Percent => self.edit(Calculator::input_percent),
            Message::ToggleSign => self.edit(Calculator::toggle_sign),
            Message::Backspace => self.edit(Calculator::backspace),
            Message::ClearEntry => self.edit(Calculator::clear_entry),
            Message::AllClear => self.edit(Calculator::all_clear),
            Message::Evaluate => self.edit(Calculator::evaluate),
            other => self.apply_action(other),
        }
    }

    fn apply_action(&mut self, message: Message) -> bool {
        match message {
            Message::CopyResult => {
                self.sender.copy_text(self.calculator.copy_value());
                self.sender.toast(tr!("toast-result-copied"));
                false
            }
            Message::RequestPaste => {
                self.sender.read_clipboard_text(Message::Pasted);
                false
            }
            Message::Pasted(text) => self.apply_paste(text.as_deref()),
            Message::ToggleHistory => {
                self.history_open = !self.history_open;
                true
            }
            Message::ReuseHistory(id) => {
                let changed = self.edit(|calc| calc.reuse_history(id));
                if self.history_open && self.info_floating.get() {
                    self.history_open = false;
                    return true;
                }
                changed
            }
            Message::ClearHistory => {
                if !self.calculator.clear_history() {
                    return false;
                }
                self.sender.toast_action(
                    tr!("toast-history-cleared"),
                    tr!("action-undo"),
                    Message::UndoClearHistory,
                );
                true
            }
            Message::UndoClearHistory => self.calculator.undo_clear_history(),
            _ => false,
        }
    }

    fn apply_paste(&mut self, text: Option<&str>) -> bool {
        let Some(text) = text else {
            self.sender.toast(tr!("toast-paste-empty"));
            return false;
        };
        match self.calculator.paste(text) {
            PasteOutcome::Applied => self.bump(true),
            PasteOutcome::Empty => {
                self.sender.toast(tr!("toast-paste-empty"));
                false
            }
            PasteOutcome::Invalid => {
                self.sender.toast(tr!("toast-paste-invalid"));
                false
            }
        }
    }

    fn edit(&mut self, action: impl FnOnce(&mut Calculator) -> bool) -> bool {
        let changed = action(&mut self.calculator);
        self.bump(changed)
    }

    fn bump(&mut self, changed: bool) -> bool {
        if changed {
            self.display_revision = self.display_revision.wrapping_add(1);
        }
        changed
    }
}

#[cfg(test)]
mod tests;
