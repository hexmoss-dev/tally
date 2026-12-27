//! Tactile calculator keypad: compact top utility bar and homogeneous 4x5
//! grid with four tonal tiers (digit, utility, operator, equals).

#[cfg(test)]
use std::{cell::Cell, rc::Rc};

use meridian_toolkit::{paint, prelude::*, style};

use crate::{Message, Tally, expr::BinOp, tr};

const KEY_SPACING: f32 = 8.0;
const UTILITY_ROW_HEIGHT: f32 = 36.0;
const UTILITY_RADIUS: f32 = 10.0;
const GRID_KEY_MIN_WIDTH: f32 = 52.0;
const GRID_KEY_MIN_HEIGHT: f32 = 44.0;
const GRID_RADIUS: f32 = 12.0;
const BACKSPACE_ICON_SIZE: f32 = 16.0;

const WHITE: style::Color = [1.0, 1.0, 1.0, 1.0];
const BLACK: style::Color = [0.0, 0.0, 0.0, 1.0];

const DIGIT_HOVER: Paint = Paint::styled(|style| {
    Paint::Color(mix_color(
        style.card.background,
        style.card.foreground,
        0.06,
    ))
});
const DIGIT_PRESSED: Paint = Paint::styled(|style| {
    Paint::Color(mix_color(
        style.card.background,
        style.card.foreground,
        0.12,
    ))
});
const OPERATOR_HOVER: Paint =
    Paint::styled(|style| Paint::Color(style::alpha(style.accent.soft, 1.4)));
const OPERATOR_PRESSED: Paint =
    Paint::styled(|style| Paint::Color(style::alpha(style.accent.soft, 1.8)));
const EQUALS_BG: Paint = Paint::styled(|style| Paint::Color(style.accent.button));
const EQUALS_HOVER: Paint =
    Paint::styled(|style| Paint::Color(mix_color(style.accent.button, WHITE, 0.10)));
const EQUALS_PRESSED: Paint =
    Paint::styled(|style| Paint::Color(mix_color(style.accent.button, BLACK, 0.15)));

#[derive(Clone, Copy)]
enum KeyTone {
    Digit,
    Utility,
    Operator,
    Equals,
}

struct KeypadMemoKey {
    #[cfg(test)]
    builds: Rc<Cell<usize>>,
}

impl PartialEq for KeypadMemoKey {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

pub(crate) fn keypad_section(app: &Tally) -> View<Message> {
    #[cfg(not(test))]
    let _ = app;
    let key = KeypadMemoKey {
        #[cfg(test)]
        builds: Rc::clone(&app.keypad_builds),
    };
    memo(key, build_keypad_section)
}

fn build_keypad_section(key: &KeypadMemoKey) -> View<Message> {
    #[cfg(not(test))]
    let _ = key;
    #[cfg(test)]
    key.builds.set(key.builds.get() + 1);
    col![top_utility_row(), main_keypad_grid()]
        .spacing(KEY_SPACING)
        .expand()
        .key("keypad")
        .into()
}

fn top_utility_row() -> View<Message> {
    let ac = utility_chip("AC", tr!("key-all-clear"), Message::AllClear, "key-ac");
    let open = utility_chip("(", tr!("key-open-paren"), Message::OpenParen, "key-lparen");
    let close = utility_chip(
        ")",
        tr!("key-close-paren"),
        Message::CloseParen,
        "key-rparen",
    );
    let back = backspace_chip();

    row![ac, open, close, back]
        .spacing(KEY_SPACING)
        .homogeneous()
        .expand_width()
        .key("utility-row")
        .into()
}

fn main_keypad_grid() -> View<Message> {
    let mut keys = Vec::with_capacity(19);
    keys.extend(first_grid_row());
    keys.extend(digit_rows());
    keys.extend(bottom_grid_row());

    grid(keys)
        .spacing(KEY_SPACING)
        .homogeneous()
        .expand()
        .key("keypad-grid")
        .into()
}

fn first_grid_row() -> [View<Message>; 4] {
    [
        named_grid_key(
            "C",
            tr!("key-clear"),
            KeyTone::Utility,
            Message::ClearEntry,
            (0, 0, 1),
            "key-clear",
        ),
        named_grid_key(
            "+\u{2215}\u{2212}",
            tr!("key-toggle-sign"),
            KeyTone::Utility,
            Message::ToggleSign,
            (1, 0, 1),
            "key-sign",
        ),
        named_grid_key(
            "%",
            tr!("key-percent"),
            KeyTone::Utility,
            Message::Percent,
            (2, 0, 1),
            "key-percent",
        ),
        named_grid_key(
            &BinOp::Div.as_display().to_string(),
            tr!("key-divide"),
            KeyTone::Operator,
            Message::Operator(BinOp::Div),
            (3, 0, 1),
            "key-div",
        ),
    ]
}

fn digit_rows() -> Vec<View<Message>> {
    let rows = [
        (['7', '8', '9'], BinOp::Mul, tr!("key-multiply"), "key-mul"),
        (['4', '5', '6'], BinOp::Sub, tr!("key-subtract"), "key-sub"),
        (['1', '2', '3'], BinOp::Add, tr!("key-add"), "key-add"),
    ];
    let mut keys = Vec::with_capacity(12);
    for (idx, (digits, op, accessible, key_id)) in rows.into_iter().enumerate() {
        let row_idx = idx + 1;
        for (col_idx, digit) in digits.into_iter().enumerate() {
            keys.push(digit_key(digit, col_idx, row_idx, 1));
        }
        keys.push(named_grid_key(
            &op.as_display().to_string(),
            accessible,
            KeyTone::Operator,
            Message::Operator(op),
            (3, row_idx, 1),
            key_id,
        ));
    }
    keys
}

fn bottom_grid_row() -> [View<Message>; 3] {
    [
        digit_key('0', 0, 4, 2),
        named_grid_key(
            ".",
            tr!("key-decimal"),
            KeyTone::Digit,
            Message::Decimal,
            (2, 4, 1),
            "key-dot",
        ),
        named_grid_key(
            "=",
            tr!("key-equals"),
            KeyTone::Equals,
            Message::Evaluate,
            (3, 4, 1),
            "key-eq",
        ),
    ]
}

fn utility_chip(
    text: &str,
    accessible: String,
    message: Message,
    id: &'static str,
) -> View<Message> {
    let glyph = label(text.to_owned())
        .font(Font::BODY.size(11.0).weight(Weight::SEMI_BOLD))
        .align(Align::Center, Align::Center);

    apply_tone(overlay![glyph].into(), KeyTone::Utility)
        .min_height(UTILITY_ROW_HEIGHT)
        .radius(UTILITY_RADIUS)
        .press_scale()
        .color_transition(Spring::QUICK)
        .on_press(message)
        .haptic(Haptic::Control)
        .accessible_name(accessible.clone())
        .tooltip(accessible)
        .expand_width()
        .key(id)
}

fn backspace_chip() -> View<Message> {
    let accessible = tr!("key-backspace");
    let symbol =
        icon("edit-clear-symbolic", BACKSPACE_ICON_SIZE).align(Align::Center, Align::Center);

    apply_tone(overlay![symbol].into(), KeyTone::Utility)
        .min_height(UTILITY_ROW_HEIGHT)
        .radius(UTILITY_RADIUS)
        .press_scale()
        .color_transition(Spring::QUICK)
        .on_press(Message::Backspace)
        .haptic(Haptic::Control)
        .accessible_name(accessible.clone())
        .tooltip(accessible)
        .expand_width()
        .key("key-backspace")
}

fn digit_key(digit: char, col: usize, row: usize, col_span: usize) -> View<Message> {
    let text = digit.to_string();
    let glyph = label(text.clone())
        .font(key_font(KeyTone::Digit))
        .align(Align::Center, Align::Center);

    finish_grid_key(
        overlay![glyph].into(),
        KeyTone::Digit,
        Message::Digit(digit),
        (col, row, col_span),
    )
    .accessible_name(text)
    .key(("key-digit", digit))
}

fn named_grid_key(
    text: &str,
    accessible: String,
    tone: KeyTone,
    message: Message,
    placement: (usize, usize, usize),
    id: &'static str,
) -> View<Message> {
    let glyph = label(text.to_owned())
        .font(key_font(tone))
        .align(Align::Center, Align::Center);

    finish_grid_key(overlay![glyph].into(), tone, message, placement)
        .accessible_name(accessible)
        .key(id)
}

fn finish_grid_key(
    view: View<Message>,
    tone: KeyTone,
    message: Message,
    (col, row, col_span): (usize, usize, usize),
) -> View<Message> {
    apply_tone(view, tone)
        .min_size(GRID_KEY_MIN_WIDTH, GRID_KEY_MIN_HEIGHT)
        .radius(GRID_RADIUS)
        .press_scale()
        .color_transition(Spring::QUICK)
        .on_press(message)
        .haptic(Haptic::Control)
        .cell(col, row, col_span, 1)
        .align(Align::Fill, Align::Fill)
        .expand()
}

fn apply_tone(view: View<Message>, tone: KeyTone) -> View<Message> {
    match tone {
        KeyTone::Digit => view
            .background(paint::CARD)
            .border(1.0, paint::CARD_RIM)
            .hover_background(DIGIT_HOVER)
            .pressed_background(DIGIT_PRESSED)
            .foreground(paint::ON_CARD),
        KeyTone::Utility => view
            .background(paint::CONTROL)
            .hover_background(paint::CONTROL_HOVER)
            .pressed_background(paint::CONTROL_PRESSED)
            .foreground(paint::ON_WINDOW),
        KeyTone::Operator => view
            .background(paint::ACCENT_SOFT)
            .hover_background(OPERATOR_HOVER)
            .pressed_background(OPERATOR_PRESSED)
            .foreground(paint::ACCENT_TEXT),
        KeyTone::Equals => view
            .background(EQUALS_BG)
            .hover_background(EQUALS_HOVER)
            .pressed_background(EQUALS_PRESSED)
            .foreground(Paint::Color(WHITE)),
    }
}

const fn key_font(tone: KeyTone) -> Font {
    match tone {
        KeyTone::Digit => Font::BODY.size(16.0).weight(Weight::MEDIUM).tabular(),
        KeyTone::Utility => Font::BODY.size(13.0).weight(Weight::SEMI_BOLD),
        KeyTone::Operator | KeyTone::Equals => Font::BODY.size(18.0).weight(Weight::SEMI_BOLD),
    }
}

const fn mix_color(base: style::Color, target: style::Color, share: f32) -> style::Color {
    [
        base[0] + (target[0] - base[0]) * share,
        base[1] + (target[1] - base[1]) * share,
        base[2] + (target[2] - base[2]) * share,
        base[3],
    ]
}
