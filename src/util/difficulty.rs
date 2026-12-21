use std::{
    f64::consts::{E, PI},
    hint,
};

use crate::util::float_ext::FloatExt;

#[expect(
    clippy::approx_constant,
    reason = "C# hardcoded literal, not Math.Sqrt(2)"
)]
pub const SQRT2: f64 = 1.414_213_562_373_095;

pub const fn bpm_to_milliseconds(bpm: f64, delimiter: Option<i32>) -> f64 {
    60_000.0 / i32_unwrap_or(delimiter, 4) as f64 / bpm
}

pub const fn milliseconds_to_bpm(ms: f64, delimiter: Option<i32>) -> f64 {
    60_000.0 / (ms * i32_unwrap_or(delimiter, 4) as f64)
}

// `Option::unwrap_or` is not const
const fn i32_unwrap_or(option: Option<i32>, default: i32) -> i32 {
    match option {
        Some(value) => value,
        None => default,
    }
}

pub fn logistic(x: f64, midpoint_offset: f64, multiplier: f64, max_value: Option<f64>) -> f64 {
    max_value.unwrap_or(1.0) / (1.0 + f64::exp(multiplier * (midpoint_offset - x)))
}

pub fn logistic_exp(exp: f64, max_value: Option<f64>) -> f64 {
    max_value.unwrap_or(1.0) / (1.0 + f64::exp(exp))
}

pub fn pow(x: f64, exponent: i32) -> f64 {
    match exponent {
        0 => 1.0,
        1 => x,
        2 => x * x,
        3 => x * x * x,
        4 => x * x * x * x,
        // * This is the largest value used in diffcalc right now.
        5 => x * x * x * x * x,
        _ => powf(x, f64::from(exponent)),
    }
}

/// [`pow`] for a count, such as a number of misses.
pub fn pow_count(x: f64, count: u32) -> f64 {
    i32::try_from(count).map_or_else(|_| powf(x, f64::from(count)), |count| pow(x, count))
}

/// osu!'s `Math.Pow`, and its `DiffUtils.Pow` with a floating-point exponent: the C library's `pow`.
///
/// The optimizer replaces `f64::powf` with cheaper operations for some constant arguments, such as
/// `x * x` for an exponent of 2, `sqrt` for 0.5 or `exp2` for a base of 2, and those can round the
/// last bit differently from `pow`. Hiding the arguments from it keeps the call to `pow`.
#[expect(clippy::disallowed_methods, reason = "the one call of `f64::powf`")]
pub fn powf(x: f64, exponent: f64) -> f64 {
    f64::powf(hint::black_box(x), hint::black_box(exponent))
}

pub fn norm<const N: usize>(p: f64, values: [f64; N]) -> f64 {
    let sum: f64 = values.into_iter().map(|x| powf(x, p)).sum();

    powf(sum, 1.0 / p)
}

pub fn bell_curve(x: f64, mean: f64, width: f64, multiplier: Option<f64>) -> f64 {
    multiplier.unwrap_or(1.0) * f64::exp(E * -(pow(x - mean, 2) / pow(width, 2)))
}

pub const fn smoothstep_bell_curve(mut x: f64) -> f64 {
    x = 0.5 - f64::abs(x - 0.5);
    x = f64::clamp(x * 2.0, 0.0, 1.0);

    x * x * (3.0 - 2.0 * x)
}

pub const fn smoothstep(x: f64, start: f64, end: f64) -> f64 {
    let x = f64::clamp((x - start) / (end - start), 0.0, 1.0);

    x * x * (3.0 - 2.0 * x)
}

pub const fn smootherstep(x: f64, start: f64, end: f64) -> f64 {
    let x = f64::clamp((x - start) / (end - start), 0.0, 1.0);

    x * x * x * (x * (6.0 * x - 15.0) + 10.0)
}

// osu.Framework.Utils.Interpolation.Lerp
pub const fn lerp(start: f64, end: f64, amount: f64) -> f64 {
    start + (end - start) * amount
}

pub const fn reverse_lerp(x: f64, start: f64, end: f64) -> f64 {
    f64::clamp((x - start) / (end - start), 0.0, 1.0)
}

pub fn erf(x: f64) -> f64 {
    #![expect(clippy::unreadable_literal, reason = "staying in-sync with lazer")]

    if FloatExt::eq(x, 0.0) {
        return 0.0;
    }

    if x.is_infinite() {
        if x.is_sign_positive() {
            return 1.0;
        }

        if x.is_sign_negative() {
            return -1.0;
        }
    }

    if x.is_nan() {
        return f64::NAN;
    }

    // * Constants for approximation (Abramowitz and Stegun formula 7.1.26)
    let t = 1.0 / (1.0 + 0.3275911 * f64::abs(x));

    let tau = t
        * (0.254829592
            + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));

    let erf = 1.0 - tau * f64::exp(-x * x);

    if x >= 0.0 { erf } else { -erf }
}

pub fn erf_inv(mut x: f64) -> f64 {
    if x <= -1.0 {
        return f64::NEG_INFINITY;
    }

    if x >= 1.0 {
        return f64::INFINITY;
    }

    if FloatExt::eq(x, 0.0) {
        return 0.0;
    }

    #[expect(clippy::items_after_statements, reason = "staying in-sync with lazer")]
    const A: f64 = 0.147;
    let sgn = f64::signum(x);
    x = f64::abs(x);

    let ln = f64::ln(1.0 - x * x);
    let t1 = 2.0 / (PI * A) + ln / 2.0;
    let t2 = ln / A;
    let base_approx = f64::sqrt(t1 * t1 - t2) - t1;

    // * Correction reduces max error from -0.005 to -0.00045.
    let c = if x >= 0.85 {
        pow((x - 0.85) / 0.293, 8)
    } else {
        0.0
    };

    sgn * (f64::sqrt(base_approx) + c)
}

/// osu!'s `Math.Cbrt` on its Linux `x86_64` servers: glibc's `cbrt` (`sysdeps/ieee754/dbl-64/s_cbrt.c`),
/// without fused multiply-adds, as `x86_64` runs it.
///
/// `f64::cbrt` is Rust's own implementation on Linux, which rounds differently from glibc's on
/// about half of all inputs.
#[expect(
    clippy::excessive_precision,
    reason = "glibc's constants, digit for digit; they round to the same doubles"
)]
pub fn cbrt(x: f64) -> f64 {
    const CBRT2: f64 = 1.259_921_049_894_873_164_8; // 2^(1/3)
    const SQR_CBRT2: f64 = 1.587_401_051_968_199_474_8; // 2^(2/3)
    const FACTOR: [f64; 5] = [1.0 / SQR_CBRT2, 1.0 / CBRT2, 1.0, CBRT2, SQR_CBRT2];

    if x == 0.0 || !x.is_finite() {
        return x + x;
    }

    let (xm, xe) = frexp(x.abs());

    let u = 0.354_895_765_043_919_860
        + ((1.508_191_937_815_848_96
            + ((-2.114_994_941_673_712_87
                + ((2.446_931_225_635_344_30
                    + ((-1.834_692_774_836_130_86
                        + (0.784_932_344_976_639_262 - 0.145_263_899_385_486_377 * xm) * xm)
                        * xm))
                    * xm))
                * xm))
            * xm);

    let t2 = u * u * u;

    let ym = u * (t2 + 2.0 * xm) / (2.0 * t2 + xm) * FACTOR[(2 + xe % 3) as usize];

    // The cube root of any finite nonzero double is a normal double, so scaling by a power of two
    // is exact.
    (if x > 0.0 { ym } else { -ym }) * f64::from_bits(((1023 + xe / 3) as u64) << 52)
}

/// C's `frexp` for a finite, positive `x`: the mantissa in [0.5, 1) and the exponent.
fn frexp(x: f64) -> (f64, i32) {
    const MANTISSA_BITS: u64 = (1 << 52) - 1;

    let (x, offset) = if x < f64::MIN_POSITIVE {
        (x * f64::from_bits(0x43F0_0000_0000_0000), -64) // 2^64 makes a subnormal normal
    } else {
        (x, 0)
    };

    let bits = x.to_bits();
    let exponent = ((bits >> 52) & 0x7FF) as i32 - 1022 + offset;

    (
        f64::from_bits((bits & MANTISSA_BITS) | (1022 << 52)),
        exponent,
    )
}

#[cfg(test)]
mod tests {
    use super::cbrt;

    #[test]
    fn cbrt_rounds_as_glibc_on_x86_64() {
        // Rust's own cube root gives a different last bit for the first four.
        let cases = [
            (774_765.135_149_827_8, 91.845_247_681_576_23),
            (797_490.558_492_713_8, 92.734_610_039_841_95),
            (165_958.795_308_116_27, 54.954_098_927_264_646),
            (230_273.722_312_540_63, 61.293_552_569_814_985),
            (-774_765.135_149_827_8, -91.845_247_681_576_23),
            (1e-310, 4.641_588_833_612_775e-104),
        ];

        for (x, expected) in cases {
            assert_eq!(cbrt(x).to_bits(), f64::to_bits(expected), "cbrt({x})");
        }

        assert_eq!(cbrt(-0.0).to_bits(), (-0.0_f64).to_bits());
        assert_eq!(cbrt(f64::INFINITY), f64::INFINITY);
        assert!(cbrt(f64::NAN).is_nan());
    }
}
