use std::str::FromStr;

use super::{CalcError, Decimal};

fn dec(text: &str) -> Decimal {
    Decimal::from_str(text).expect("valid decimal literal")
}

#[test]
fn zero_point_one_plus_zero_point_two_is_exact() {
    let sum = dec("0.1").checked_add(dec("0.2")).unwrap();
    assert_eq!(sum, dec("0.3"));
    assert_eq!(sum.format_ascii(), "0.3");
    assert_eq!(sum.format_display(), "0.3");
}

#[test]
fn normalizes_trailing_zeros_and_negative_zero() {
    assert_eq!(dec("-0.000"), Decimal::ZERO);
    assert_eq!(dec("0012.34000"), dec("12.34"));
    assert_eq!(dec("12.34000").format_ascii(), "12.34");
    assert_eq!(dec("-0").format_display(), "0");
    assert_eq!(dec(".5").format_ascii(), "0.5");
    assert_eq!(dec("5.").format_ascii(), "5");
    assert_eq!(dec("0.005").format_ascii(), "0.005");
    assert_eq!(dec("0.0001").format_ascii(), "0.0001");
    assert_eq!(dec("1.005").format_ascii(), "1.005");
    assert_eq!(dec("0.000000000000000000000000000001"), dec("1e-30"));
}

#[test]
fn subtraction_and_cancellation() {
    let diff = dec("1.000000000000000000000000001")
        .checked_sub(dec("1"))
        .unwrap();
    assert_eq!(diff, dec("1e-27"));
    assert_eq!(dec("5.5").checked_sub(dec("5.5")).unwrap(), Decimal::ZERO);
    assert_eq!(
        dec("3.2").checked_sub(dec("5.7")).unwrap().format_display(),
        "\u{2212}2.5"
    );
}

#[test]
fn addition_with_huge_exponent_gap_preserves_precision() {
    let base = dec("1");
    let tiny = dec("1e-40");
    assert_eq!(base.checked_add(tiny).unwrap(), base);
    assert_eq!(base.checked_sub(tiny).unwrap(), base);

    let boundary_down = dec("6e-29");
    let reduced = base.checked_sub(boundary_down).unwrap();
    assert_eq!(reduced, dec("0.9999999999999999999999999999"));
}

#[test]
fn multiplication_wide_precision_and_half_even_rounding() {
    let a = dec("1234567890123456789012345678");
    let b = dec("9876543210987654321098765432");
    let product = a.checked_mul(b).unwrap();
    assert_eq!(product.format_ascii(), "1.219326311370218e55");

    let nines = dec("9999999999999999999999999999");
    let squared = nines.checked_mul(nines).unwrap();
    assert_eq!(squared, dec("9999999999999999999999999998e28"));
    assert_eq!(squared.format_ascii(), "1e56");
    assert_eq!(nines.checked_add(dec("0.6")).unwrap(), dec("1e28"));

    assert_eq!(
        dec("0.2").checked_mul(dec("0.1")).unwrap().format_ascii(),
        "0.02"
    );
    assert_eq!(
        dec("-2.5").checked_mul(dec("-4")).unwrap().format_ascii(),
        "10"
    );
}

#[test]
fn division_exact_repeating_and_half_even_rounding() {
    let one_third = dec("1").checked_div(dec("3")).unwrap();
    assert_eq!(one_third.format_ascii(), "0.3333333333333333");
    let back_to_one = one_third.checked_mul(dec("3")).unwrap();
    assert_eq!(back_to_one.format_ascii(), "1");

    let two_thirds = dec("2").checked_div(dec("3")).unwrap();
    assert_eq!(two_thirds.format_ascii(), "0.6666666666666667");

    assert_eq!(
        dec("1").checked_div(dec("8")).unwrap().format_ascii(),
        "0.125"
    );
    assert_eq!(dec("0").checked_div(dec("99")).unwrap(), Decimal::ZERO);
}

#[test]
fn division_by_zero_and_overflow_errors() {
    assert_eq!(
        dec("5").checked_div(Decimal::ZERO),
        Err(CalcError::DivisionByZero)
    );
    assert_eq!(
        Decimal::ZERO.checked_div(Decimal::ZERO),
        Err(CalcError::DivisionByZero)
    );
    assert_eq!(
        dec("1e200").checked_mul(dec("1e200")),
        Err(CalcError::Overflow)
    );
    assert_eq!(
        dec("1e200").checked_div(dec("1e-200")),
        Err(CalcError::Overflow)
    );
    assert_eq!(Decimal::from_str("1e301"), Err(CalcError::Overflow));
    assert_eq!(
        dec("1e-200").checked_mul(dec("1e-200")).unwrap(),
        Decimal::ZERO
    );
}

#[test]
fn scientific_and_fixed_display_thresholds() {
    assert_eq!(dec("1e-9").format_ascii(), "0.000000001");
    assert_eq!(dec("1e-10").format_ascii(), "1e-10");
    assert_eq!(dec("1e-10").format_display(), "1e\u{2212}10");
    assert_eq!(dec("9999999999999999").format_ascii(), "9999999999999999");
    assert_eq!(dec("1e16").format_ascii(), "1e16");
    assert_eq!(dec("-1.5e20").format_display(), "\u{2212}1.5e20");
}

#[test]
fn rejects_invalid_decimal_strings() {
    for bad in ["", ".", "+", "-", "1.2.3", "1e", "1e+", "abc", "12e3.4"] {
        assert_eq!(
            Decimal::from_str(bad),
            Err(CalcError::InvalidExpression),
            "expected {bad:?} to fail"
        );
    }
}

#[test]
fn display_rounding_near_max_magnitude_round_trips() {
    let near_max = dec("9.9999999999999996e300");
    let formatted = near_max.format_ascii();
    assert_eq!(formatted, "9.999999999999999e300");
    assert!(
        Decimal::from_str(&formatted).is_ok(),
        "formatted {formatted:?} must round-trip through Decimal::from_str"
    );
}
