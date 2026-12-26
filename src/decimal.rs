//! Normalized exact base-10 decimal arithmetic with checked overflow and
//! half-to-even rounding.

use std::{cmp::Ordering, fmt, str::FromStr};

use thiserror::Error;

/// Internal decimal precision in significant digits (`10^28 - 1` fits in `i128`).
const PRECISION: usize = 28;
/// Maximum significant digits shown in formatted output.
const DISPLAY_PRECISION: usize = 16;
/// Highest normalized mantissa magnitude (`10^28 - 1`).
const MAX_MANTISSA: u128 = 9_999_999_999_999_999_999_999_999_999;
/// Base-`10^14` limb radix for exact 28-digit × 28-digit multiplication.
const LIMB_BASE: u128 = 100_000_000_000_000;
const LIMB_DIGITS: usize = 14;
/// Alignment window in digits for addition/subtraction (`10^34` fits in `i128`).
const ADD_ALIGN_DIGITS: i32 = 34;
/// Exponent bounds on the most significant digit (`10^-300` to `10^300`).
const MIN_MAGNITUDE: i32 = -300;
const MAX_MAGNITUDE: i32 = 300;
/// Fixed-point display range (`10^-9 <= |x| < 10^16`); values outside use scientific notation.
const FIXED_MIN_MAGNITUDE: i32 = -9;
const FIXED_MAX_MAGNITUDE: i32 = 15;
/// Unicode typographic minus sign used in display output.
const MINUS_SIGN: char = '\u{2212}';

const POW10: [u128; 39] = build_pow10();

const fn build_pow10() -> [u128; 39] {
    let mut table = [1_u128; 39];
    let mut idx = 1;
    while idx < table.len() {
        table[idx] = table[idx - 1] * 10;
        idx += 1;
    }
    table
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(crate) enum CalcError {
    #[error("cannot divide by zero")]
    DivisionByZero,
    #[error("result out of range")]
    Overflow,
    #[error("invalid expression")]
    InvalidExpression,
    #[error("unmatched parentheses")]
    MismatchedParentheses,
}

/// Exact normalized base-10 decimal representing `mantissa * 10^exponent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Decimal {
    mantissa: i128,
    exponent: i32,
}

impl Decimal {
    pub(crate) const ZERO: Self = Self {
        mantissa: 0,
        exponent: 0,
    };

    pub(crate) const HUNDRED: Self = Self {
        mantissa: 1,
        exponent: 2,
    };

    pub(crate) const fn is_zero(self) -> bool {
        self.mantissa == 0
    }

    pub(crate) const fn neg(self) -> Self {
        Self {
            mantissa: -self.mantissa,
            exponent: self.exponent,
        }
    }

    pub(crate) fn checked_add(self, rhs: Self) -> Result<Self, CalcError> {
        if self.is_zero() {
            return Ok(rhs);
        }
        if rhs.is_zero() {
            return Ok(self);
        }
        let left_top = top_place(self);
        let right_top = top_place(rhs);
        let max_top = left_top.max(right_top);
        let min_exp = self.exponent.min(rhs.exponent);
        let target_exp = min_exp.max(max_top.saturating_sub(ADD_ALIGN_DIGITS));

        let (scaled_left, rem_left) = align_for_add(self, target_exp);
        let (scaled_right, rem_right) = align_for_add(rhs, target_exp);
        let rem_sign = rem_left + rem_right;
        let sum = scaled_left + scaled_right;

        if rem_sign == 0 {
            return normalize(sum < 0, sum.unsigned_abs(), target_exp, false);
        }
        let sum_negative = sum < 0;
        let mut magnitude = sum.unsigned_abs();
        let rem_negative = rem_sign < 0;
        if sum_negative != rem_negative {
            magnitude -= 1;
        }
        normalize(sum_negative, magnitude, target_exp, true)
    }

    pub(crate) fn checked_sub(self, rhs: Self) -> Result<Self, CalcError> {
        self.checked_add(rhs.neg())
    }

    pub(crate) fn checked_mul(self, rhs: Self) -> Result<Self, CalcError> {
        if self.is_zero() || rhs.is_zero() {
            return Ok(Self::ZERO);
        }
        let negative = (self.mantissa < 0) ^ (rhs.mantissa < 0);
        let exp = self
            .exponent
            .checked_add(rhs.exponent)
            .ok_or(CalcError::Overflow)?;
        let limbs = mul_base14(self.mantissa.unsigned_abs(), rhs.mantissa.unsigned_abs());
        let total = limb_digit_count(limbs);
        if total <= 36 {
            let value = limbs[1] * LIMB_BASE * LIMB_BASE + limbs[2] * LIMB_BASE + limbs[3];
            return normalize(negative, value, exp, false);
        }
        let drop = total - (PRECISION + 1);
        let (shifted, sticky) = shift_right_base14(limbs, drop);
        let shifted_exp = exp
            .checked_add(i32::from(drop as u8))
            .ok_or(CalcError::Overflow)?;
        normalize(negative, shifted, shifted_exp, sticky)
    }

    pub(crate) fn checked_div(self, rhs: Self) -> Result<Self, CalcError> {
        if rhs.is_zero() {
            return Err(CalcError::DivisionByZero);
        }
        if self.is_zero() {
            return Ok(Self::ZERO);
        }
        let negative = (self.mantissa < 0) ^ (rhs.mantissa < 0);
        let mut exp = self
            .exponent
            .checked_sub(rhs.exponent)
            .ok_or(CalcError::Overflow)?;
        let divisor = rhs.mantissa.unsigned_abs();
        let dividend = self.mantissa.unsigned_abs();
        let mut quotient = dividend / divisor;
        let mut remainder = dividend % divisor;

        while remainder != 0 && (quotient == 0 || digit_count(quotient) < PRECISION) {
            remainder *= 10;
            let digit = remainder / divisor;
            remainder %= divisor;
            quotient = quotient * 10 + digit;
            exp = exp.checked_sub(1).ok_or(CalcError::Overflow)?;
        }

        if remainder != 0 {
            let twice = remainder * 2;
            if twice > divisor || (twice == divisor && (quotient & 1) == 1) {
                quotient += 1;
            }
        }
        normalize(negative, quotient, exp, false)
    }

    pub(crate) fn format_ascii(self) -> String {
        if self.is_zero() {
            return "0".to_owned();
        }
        let (rounded, exp) = round_for_display(self.mantissa.unsigned_abs(), self.exponent);
        if rounded == 0 {
            return "0".to_owned();
        }
        let digits = rounded.to_string();
        let magnitude = exp + i32::from(digits.len() as u8) - 1;
        let mut out = String::new();
        if self.mantissa < 0 {
            out.push('-');
        }
        if (FIXED_MIN_MAGNITUDE..=FIXED_MAX_MAGNITUDE).contains(&magnitude) {
            append_fixed(&mut out, &digits, exp, magnitude);
        } else {
            append_scientific(&mut out, &digits, magnitude);
        }
        out
    }

    pub(crate) fn format_display(self) -> String {
        self.format_ascii().replace('-', "\u{2212}")
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format_ascii())
    }
}

impl FromStr for Decimal {
    type Err = CalcError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(CalcError::InvalidExpression);
        }
        let (negative, rest) = strip_sign(trimmed);
        let (mantissa_part, exp_offset) = split_exponent(rest)?;
        let parsed = parse_mantissa(mantissa_part)?;
        if parsed.digits == 0 {
            return Ok(Self::ZERO);
        }
        let total_exp = match parsed.exponent.checked_add(exp_offset) {
            Some(sum) => sum,
            None if exp_offset < 0 => return Ok(Self::ZERO),
            None => return Err(CalcError::Overflow),
        };
        normalize(negative, parsed.digits, total_exp, parsed.sticky)
    }
}

struct ParsedMantissa {
    digits: u128,
    exponent: i32,
    sticky: bool,
}

fn strip_sign(text: &str) -> (bool, &str) {
    if let Some(rest) = text
        .strip_prefix('-')
        .or_else(|| text.strip_prefix(MINUS_SIGN))
    {
        (true, rest)
    } else if let Some(rest) = text.strip_prefix('+') {
        (false, rest)
    } else {
        (false, text)
    }
}

fn split_exponent(text: &str) -> Result<(&str, i32), CalcError> {
    let Some(pos) = text.find(['e', 'E']) else {
        return Ok((text, 0));
    };
    let (mantissa, exp_part) = text.split_at(pos);
    let exp_str = &exp_part[1..];
    let (neg_exp, digits) = strip_sign(exp_str);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(CalcError::InvalidExpression);
    }
    let mut value: i64 = 0;
    for byte in digits.bytes() {
        value = value
            .saturating_mul(10)
            .saturating_add(i64::from(byte - b'0'));
    }
    let clamped = value.min(1_000_000) as i32;
    Ok((mantissa, if neg_exp { -clamped } else { clamped }))
}

fn parse_mantissa(text: &str) -> Result<ParsedMantissa, CalcError> {
    let mut saw_digit = false;
    let mut saw_dot = false;
    let mut digits = 0_u128;
    let mut sig_count = 0_usize;
    let mut exponent = 0_i32;
    let mut sticky = false;

    for byte in text.bytes() {
        if byte == b'.' {
            if saw_dot {
                return Err(CalcError::InvalidExpression);
            }
            saw_dot = true;
            continue;
        }
        if !byte.is_ascii_digit() {
            return Err(CalcError::InvalidExpression);
        }
        saw_digit = true;
        let digit = u128::from(byte - b'0');
        if digits == 0 && digit == 0 {
            if saw_dot {
                exponent = exponent.saturating_sub(1);
            }
            continue;
        }
        if sig_count <= PRECISION {
            digits = digits * 10 + digit;
            sig_count += 1;
            if saw_dot {
                exponent = exponent.saturating_sub(1);
            }
        } else {
            sticky |= digit != 0;
            if !saw_dot {
                exponent = exponent.saturating_add(1);
            }
        }
    }

    if !saw_digit {
        return Err(CalcError::InvalidExpression);
    }
    Ok(ParsedMantissa {
        digits,
        exponent,
        sticky,
    })
}

fn digit_count(value: u128) -> usize {
    if value == 0 {
        1
    } else {
        value.ilog10() as usize + 1
    }
}

fn top_place(value: Decimal) -> i32 {
    value.exponent + i32::from(digit_count(value.mantissa.unsigned_abs()) as u8)
}

fn align_for_add(value: Decimal, target_exp: i32) -> (i128, i8) {
    let shift = value.exponent - target_exp;
    if shift >= 0 {
        let factor = POW10[shift as usize].cast_signed();
        return (value.mantissa * factor, 0);
    }
    let drop = (-shift) as usize;
    let sign = if value.mantissa < 0 { -1_i8 } else { 1_i8 };
    let abs = value.mantissa.unsigned_abs();
    if drop >= digit_count(abs) {
        return (0, sign);
    }
    let divisor = POW10[drop];
    let scaled = (abs / divisor).cast_signed();
    let rem_sign = if abs.is_multiple_of(divisor) { 0 } else { sign };
    let signed = if value.mantissa < 0 { -scaled } else { scaled };
    (signed, rem_sign)
}

fn mul_base14(left: u128, right: u128) -> [u128; 4] {
    let (left_high, left_low) = (left / LIMB_BASE, left % LIMB_BASE);
    let (right_high, right_low) = (right / LIMB_BASE, right % LIMB_BASE);
    let low = left_low * right_low;
    let mid = left_low * right_high + left_high * right_low;
    let high = left_high * right_high;

    let limb3 = low % LIMB_BASE;
    let carry2 = low / LIMB_BASE + mid;
    let limb2 = carry2 % LIMB_BASE;
    let carry1 = carry2 / LIMB_BASE + high;
    let limb1 = carry1 % LIMB_BASE;
    let limb0 = carry1 / LIMB_BASE;
    [limb0, limb1, limb2, limb3]
}

fn limb_digit_count(limbs: [u128; 4]) -> usize {
    if limbs[0] > 0 {
        3 * LIMB_DIGITS + digit_count(limbs[0])
    } else if limbs[1] > 0 {
        2 * LIMB_DIGITS + digit_count(limbs[1])
    } else if limbs[2] > 0 {
        LIMB_DIGITS + digit_count(limbs[2])
    } else {
        digit_count(limbs[3])
    }
}

fn shift_right_base14(limbs: [u128; 4], drop: usize) -> (u128, bool) {
    let whole_limbs = drop / LIMB_DIGITS;
    let rem_digits = drop % LIMB_DIGITS;
    let count = limbs.len() - whole_limbs;
    let mut sticky = limbs[count..].iter().any(|&limb| limb != 0);
    let divisor = POW10[rem_digits];
    let mut acc = 0_u128;
    let mut carry = 0_u128;
    for &limb in &limbs[..count] {
        let combined = carry * LIMB_BASE + limb;
        let quotient = combined / divisor;
        carry = combined % divisor;
        acc = acc * LIMB_BASE + quotient;
    }
    sticky |= carry != 0;
    (acc, sticky)
}

fn round_half_even_div(value: u128, divisor: u128, sticky: bool) -> u128 {
    let quotient = value / divisor;
    let remainder = value % divisor;
    let half = divisor / 2;
    match remainder.cmp(&half) {
        Ordering::Greater => quotient + 1,
        Ordering::Less => quotient,
        Ordering::Equal => {
            if sticky || (quotient & 1) == 1 {
                quotient + 1
            } else {
                quotient
            }
        }
    }
}

fn normalize(
    negative: bool,
    mut abs: u128,
    mut exp: i32,
    mut sticky: bool,
) -> Result<Decimal, CalcError> {
    if abs == 0 {
        return Ok(Decimal::ZERO);
    }
    while abs > MAX_MANTISSA {
        let excess = digit_count(abs) - PRECISION;
        abs = round_half_even_div(abs, POW10[excess], sticky);
        sticky = false;
        exp = exp
            .checked_add(i32::from(excess as u8))
            .ok_or(CalcError::Overflow)?;
    }
    while abs.is_multiple_of(10) {
        abs /= 10;
        exp = exp.checked_add(1).ok_or(CalcError::Overflow)?;
    }
    let magnitude = exp
        .checked_add(i32::from(digit_count(abs) as u8) - 1)
        .ok_or(CalcError::Overflow)?;
    if magnitude > MAX_MAGNITUDE {
        return Err(CalcError::Overflow);
    }
    if magnitude < MIN_MAGNITUDE {
        return Ok(Decimal::ZERO);
    }
    let signed = abs.cast_signed();
    let mantissa = if negative { -signed } else { signed };
    Ok(Decimal {
        mantissa,
        exponent: exp,
    })
}

fn round_for_display(mut abs: u128, mut exp: i32) -> (u128, i32) {
    let max_display = POW10[DISPLAY_PRECISION] - 1;
    while abs > max_display {
        let excess = digit_count(abs) - DISPLAY_PRECISION;
        abs = round_half_even_div(abs, POW10[excess], false);
        exp += i32::from(excess as u8);
    }
    if abs != 0 {
        let magnitude = exp + i32::from(digit_count(abs) as u8) - 1;
        if magnitude > MAX_MAGNITUDE {
            abs = max_display;
            exp = MAX_MAGNITUDE - i32::from(DISPLAY_PRECISION as u8 - 1);
        }
    }
    while abs != 0 && abs.is_multiple_of(10) {
        abs /= 10;
        exp += 1;
    }
    (abs, exp)
}

fn append_fixed(out: &mut String, digits: &str, exp: i32, magnitude: i32) {
    if exp >= 0 {
        out.push_str(digits);
        for _ in 0..exp {
            out.push('0');
        }
    } else if magnitude >= 0 {
        let split = (magnitude + 1) as usize;
        out.push_str(&digits[..split]);
        out.push('.');
        out.push_str(&digits[split..]);
    } else {
        out.push_str("0.");
        for _ in 0..(-magnitude - 1) {
            out.push('0');
        }
        out.push_str(digits);
    }
}

fn append_scientific(out: &mut String, digits: &str, magnitude: i32) {
    let (head, tail) = digits.split_at(1);
    out.push_str(head);
    if !tail.is_empty() {
        out.push('.');
        out.push_str(tail);
    }
    out.push('e');
    out.push_str(&magnitude.to_string());
}

#[cfg(test)]
mod tests;
