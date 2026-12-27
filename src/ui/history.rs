//! Calculation history sidebar: heading with pluralized count, clear action,
//! clickable click-to-reuse entries, and empty state.

#[cfg(test)]
use std::cell::Cell;
use std::rc::Rc;

use meridian_toolkit::{paint, prelude::*, style};

use crate::{Message, Tally, calculator::HistoryEntry, tr};

const HEADER_PADDING: Insets = Insets {
    top: 12.0,
    right: 12.0,
    bottom: 8.0,
    left: 16.0,
};
const LIST_MARGIN: Insets = Insets {
    top: 4.0,
    right: 12.0,
    bottom: 12.0,
    left: 12.0,
};

struct HistoryMemoKey {
    revision: u64,
    entries: Rc<[HistoryEntry]>,
    #[cfg(test)]
    builds: Rc<Cell<usize>>,
}

impl PartialEq for HistoryMemoKey {
    fn eq(&self, other: &Self) -> bool {
        self.revision == other.revision
    }
}

pub(crate) fn panel(app: &Tally) -> View<Message> {
    let key = HistoryMemoKey {
        revision: app.history_revision,
        entries: Rc::clone(&app.history_snapshot),
        #[cfg(test)]
        builds: Rc::clone(&app.history_builds),
    };
    memo(key, build_panel)
}

fn build_panel(key: &HistoryMemoKey) -> View<Message> {
    #[cfg(test)]
    key.builds.set(key.builds.get() + 1);
    let entries = key.entries.as_ref();
    let body: View<Message> = if entries.is_empty() {
        empty_state(
            "accessories-calculator-symbolic",
            tr!("history-empty-title"),
        )
        .description(tr!("history-empty-description"))
        .into()
    } else {
        let rows: Vec<View<Message>> = entries.iter().map(history_row).collect();
        scroll(
            Axis::Down,
            col![
                card_list(rows)
                    .on_glass()
                    .animated()
                    .margin(LIST_MARGIN)
                    .key("history-list"),
            ],
        )
        .expand()
        .into()
    };

    col![header(entries.len()), body]
        .expand()
        .key("history-panel")
        .into()
}

fn header(count: usize) -> View<Message> {
    let subtitle = (count > 0).then(|| {
        label(tr!("history-count", count = count))
            .font(Font::SMALL.tabular())
            .color(Paint::Foreground(style::DIM))
            .align(Align::Start, Align::Center)
    });
    let titles = col![
        label(tr!("history-heading"))
            .font(Font::HEADING)
            .align(Align::Start, Align::Center),
        ..subtitle,
    ]
    .spacing(2.0)
    .expand_width();

    let clear = (count > 0).then(|| {
        icon_button("user-trash-symbolic", tr!("action-clear-history"))
            .flat()
            .small()
            .on_press(Message::ClearHistory)
            .align(Align::End, Align::Center)
            .key("history-clear-btn")
    });

    row![titles, ..clear]
        .spacing(8.0)
        .padding(HEADER_PADDING)
        .align(Align::Fill, Align::Center)
        .expand_width()
        .key("history-header")
        .into()
}

fn history_row(entry: &HistoryEntry) -> View<Message> {
    let reuse_label = tr!(
        "history-reuse",
        result = &entry.result_display,
        expression = &entry.display_expression
    );

    col![
        label(entry.display_expression.clone())
            .font(Font::SMALL.tabular())
            .color(Paint::Foreground(style::DIM))
            .ellipsize()
            .align(Align::End, Align::Center),
        label(entry.result_display.clone())
            .font(Font::HEADING.tabular())
            .ellipsize()
            .align(Align::End, Align::Center),
    ]
    .spacing(2.0)
    .padding(Insets::xy(14.0, 10.0))
    .align(Align::Fill, Align::Center)
    .hover_background(paint::LIST_ROW_HOVER)
    .pressed_background(paint::LIST_ROW_PRESSED)
    .color_transition(Spring::QUICK)
    .on_press(Message::ReuseHistory(entry.id))
    .haptic(Haptic::Control)
    .accessible_name(reuse_label)
    .key(("history-row", entry.id))
    .into()
}
