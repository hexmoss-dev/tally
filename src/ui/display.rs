//! Readout display card: secondary evaluated expression, tabular primary
//! readout with horizontal overflow scroll, and live preview or error line.

use meridian_toolkit::{paint, prelude::*, style};

use crate::{Message, calculator::Calculator, decimal::CalcError, tr};

const CARD_RADIUS: f32 = 16.0;
const CARD_PAD_X: f32 = 16.0;
const CARD_PAD_Y: f32 = 10.0;
const SECONDARY_HEIGHT: f32 = 18.0;
const PRIMARY_HEIGHT: f32 = 44.0;
const PREVIEW_HEIGHT: f32 = 20.0;
const LINE_SPACING: f32 = 2.0;

pub(crate) fn readout_card(calculator: &Calculator, scroll_revision: u64) -> View<Message> {
    let secondary = secondary_line(calculator.secondary_display());
    let primary = primary_line(&calculator.primary_display(), scroll_revision);
    let footer = footer_line(calculator.error(), calculator.preview_display());

    col![secondary, primary, footer]
        .spacing(LINE_SPACING)
        .padding(Insets::xy(CARD_PAD_X, CARD_PAD_Y))
        .background(paint::CARD)
        .border(1.0, paint::CARD_RIM)
        .radius(CARD_RADIUS)
        .clip()
        .expand_width()
        .key("display-card")
        .into()
}

fn secondary_line(evaluated: Option<String>) -> View<Message> {
    let text = evaluated.map(|value| {
        label(value)
            .font(Font::SMALL.tabular())
            .color(Paint::Foreground(style::DIM))
            .ellipsize()
            .align(Align::End, Align::Center)
    });
    overlay![..text]
        .min_height(SECONDARY_HEIGHT)
        .expand_width()
        .key("display-secondary")
        .into()
}

fn primary_line(text: &str, scroll_revision: u64) -> View<Message> {
    let readout = label(text.to_owned())
        .font(primary_font(text.chars().count()))
        .color(paint::ON_CARD)
        .align(Align::End, Align::Center)
        .accessible_name(tr!("display-expression-name"));
    let track = overlay![readout]
        .min_height(PRIMARY_HEIGHT)
        .align(Align::Fill, Align::Center);

    scroll(Axis::Across, track)
        .jump_to(f32::INFINITY, scroll_revision)
        .hide_scrollbar()
        .min_height(PRIMARY_HEIGHT)
        .expand_width()
        .key("display-primary")
        .into()
}

fn footer_line(error: Option<CalcError>, preview: Option<String>) -> View<Message> {
    let inner: Option<View<Message>> = if let Some(err) = error {
        Some(
            label(error_message(err))
                .font(Font::BODY.size(11.0))
                .color(paint::ERROR_TEXT)
                .ellipsize()
                .align(Align::End, Align::Center)
                .into(),
        )
    } else {
        preview.map(|value| {
            label(value)
                .font(Font::BODY.size(12.0).tabular())
                .color(Paint::Foreground(style::DIM))
                .ellipsize()
                .align(Align::End, Align::Center)
                .accessible_name(tr!("display-preview-name"))
                .into()
        })
    };

    overlay![..inner]
        .min_height(PREVIEW_HEIGHT)
        .expand_width()
        .key("display-footer")
        .into()
}

const fn primary_font(char_count: usize) -> Font {
    let points = match char_count {
        0..=11 => 28.0,
        12..=15 => 22.0,
        16..=20 => 18.0,
        _ => 15.0,
    };
    Font::LARGE_TITLE.size(points).bold().tabular()
}

fn error_message(error: CalcError) -> String {
    match error {
        CalcError::DivisionByZero => tr!("error-divide-by-zero"),
        CalcError::Overflow => tr!("error-overflow"),
        CalcError::InvalidExpression => tr!("error-invalid-expression"),
        CalcError::MismatchedParentheses => tr!("error-mismatched-parentheses"),
    }
}
