use super::f32_to_f16_bits;

#[test]
fn scalar_f32_to_f16_handles_special_values() {
    for (value, expected) in [
        (0.0, 0x0000),
        (-0.0, 0x8000),
        (1.0, 0x3c00),
        (-1.0, 0xbc00),
        (65504.0, 0x7bff),
        (-65504.0, 0xfbff),
        (f32::INFINITY, 0x7c00),
        (f32::NEG_INFINITY, 0xfc00),
        (f32::NAN, 0x7e00),
        (-f32::NAN, 0xfe00),
        (65520.0, 0x7c00),
        (-65520.0, 0xfc00),
        (1.0e10, 0x7c00),
    ] {
        assert_eq!(f32_to_f16_bits(value), expected, "{value:?}");
    }
}

#[test]
fn scalar_f32_to_f16_rounds_subnormals_to_nearest_even() {
    for (value, expected) in [
        (2.0_f32.powi(-25), 0x0000),
        (f32::from_bits(0x3300_0001), 0x0001),
        (2.0_f32.powi(-24), 0x0001),
        (-2.0_f32.powi(-25), 0x8000),
        (-2.0_f32.powi(-24), 0x8001),
        (2.0_f32.powi(-14), 0x0400),
    ] {
        assert_eq!(f32_to_f16_bits(value), expected, "{value:?}");
    }
}

#[test]
fn scalar_f32_to_f16_rounds_normal_values_to_nearest_even() {
    for (value, expected) in [
        (1.0 + 2.0_f32.powi(-11), 0x3c00),
        (1.0 + 3.0 * 2.0_f32.powi(-11), 0x3c02),
        (1.0 + 5.0 * 2.0_f32.powi(-11), 0x3c02),
        (1.0 + 7.0 * 2.0_f32.powi(-11), 0x3c04),
        (-(1.0 + 2.0_f32.powi(-11)), 0xbc00),
    ] {
        assert_eq!(f32_to_f16_bits(value), expected, "{value:?}");
    }
}

#[test]
fn scalar_f32_to_f16_matches_half_across_representative_finite_values() {
    for bits in [
        0x0000_0000, 0x8000_0000, 0x0000_0001, 0x007f_ffff, 0x0080_0000, 0x3300_0000,
        0x3300_0001, 0x387f_e000, 0x3880_0000, 0x3b80_0000, 0x3b80_8000, 0x3bc0_0000,
        0x3c00_0000, 0x3c00_1000, 0x3c00_1800, 0x3c00_2000, 0x477f_e000, 0x477f_f000,
        0x4780_0000, 0x7b7f_ffff,
    ] {
        let value = f32::from_bits(bits);
        assert_eq!(f32_to_f16_bits(value), half::f16::from_f32(value).to_bits(), "{value:?} (0x{bits:08x})");
    }
}
