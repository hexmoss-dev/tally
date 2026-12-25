//! Calculator page layout and history sidebar entry points.

mod display;
mod history;
mod keypad;

use meridian_toolkit::prelude::*;

use crate::{Message, Tally};

const CONTENT_MAX_WIDTH: f32 = 440.0;
const PAGE_SIDE_PADDING: f32 = 14.0;
const PAGE_TOP_PADDING: f32 = 4.0;
const PAGE_BOTTOM_PADDING: f32 = 14.0;
const SECTION_SPACING: f32 = 12.0;

pub(crate) fn calculator_page(app: &Tally) -> View<Message> {
    let content = col![
        display::readout_card(&app.calculator, app.display_revision),
        keypad::keypad_section(),
    ]
    .spacing(SECTION_SPACING)
    .padding(Insets {
        top: PAGE_TOP_PADDING,
        right: PAGE_SIDE_PADDING,
        bottom: PAGE_BOTTOM_PADDING,
        left: PAGE_SIDE_PADDING,
    })
    .clamp(CONTENT_MAX_WIDTH, CONTENT_MAX_WIDTH)
    .expand();

    overlay![content].expand().key("calculator-page").into()
}

pub(crate) fn history_panel(app: &Tally) -> View<Message> {
    history::panel(&app.calculator)
}
