use crate::types::{Greeks, PricingInputs, Right};
use std::f64::consts::{PI, SQRT_2};

/// Complementary error function via the regularized incomplete gamma at a=1/2.
/// Series near zero and a continued fraction in the tail avoid cancellation.
pub fn erfc(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    if x < 0.0 {
        return 2.0 - erfc(-x);
    }
    if x == 0.0 {
        return 1.0;
    }
    if x > 27.0 {
        return 0.0;
    }
    let z = x * x;
    let scale = (-z + 0.5 * z.ln() - 0.5 * PI.ln()).exp();
    if z < 1.5 {
        let mut term = 2.0;
        let mut sum = term;
        for n in 1..200 {
            term *= z / (0.5 + n as f64);
            sum += term;
            if term.abs() < sum.abs() * 1e-16 {
                break;
            }
        }
        1.0 - scale * sum
    } else {
        let mut b = z + 0.5;
        let mut c = 1e300;
        let mut d = 1.0 / b;
        let mut h = d;
        for n in 1..200 {
            let a = -(n as f64) * (n as f64 - 0.5);
            b += 2.0;
            d = a * d + b;
            if d.abs() < 1e-300 {
                d = 1e-300;
            }
            c = b + a / c;
            if c.abs() < 1e-300 {
                c = 1e-300;
            }
            d = 1.0 / d;
            let delta = d * c;
            h *= delta;
            if (delta - 1.0).abs() < 1e-16 {
                break;
            }
        }
        scale * h
    }
}
pub fn normal_cdf(x: f64) -> f64 {
    0.5 * erfc(-x / SQRT_2)
}
pub fn normal_pdf(x: f64) -> f64 {
    (-0.5 * x * x).exp() / (2.0 * PI).sqrt()
}
fn terms(i: &PricingInputs) -> (f64, f64, f64, f64) {
    let sqrt_t = i.ttm_years.sqrt();
    let sigma_sqrt_t = i.volatility * sqrt_t;
    let drift = (i.spot.ln() - i.strike.ln()) / sigma_sqrt_t
        + ((i.rate - i.dividend) * sqrt_t) / i.volatility;
    let half_sigma_sqrt_t = (0.5 * i.volatility) * sqrt_t;
    (
        drift + half_sigma_sqrt_t,
        drift - half_sigma_sqrt_t,
        (-i.dividend * i.ttm_years).exp(),
        (-i.rate * i.ttm_years).exp(),
    )
}
pub fn bsm_price(i: &PricingInputs) -> f64 {
    let (d1, d2, q, r) = terms(i);
    match i.right {
        Right::Call => i.spot * q * normal_cdf(d1) - i.strike * r * normal_cdf(d2),
        Right::Put => i.strike * r * normal_cdf(-d2) - i.spot * q * normal_cdf(-d1),
    }
}
pub fn greeks(i: &PricingInputs) -> Greeks {
    let (d1, d2, q, r) = terms(i);
    let sign = if i.right == Right::Call { 1.0 } else { -1.0 };
    Greeks {
        delta: sign * q * normal_cdf(sign * d1),
        gamma: q * normal_pdf(d1) / (i.spot * i.volatility * i.ttm_years.sqrt()),
        theta: (-i.spot * q * normal_pdf(d1) * i.volatility / (2.0 * i.ttm_years.sqrt())
            - sign * i.rate * i.strike * r * normal_cdf(sign * d2)
            + sign * i.dividend * i.spot * q * normal_cdf(sign * d1))
            / 365.0,
        vega: i.spot * q * normal_pdf(d1) * i.ttm_years.sqrt() / 100.0,
        volatility: i.volatility,
    }
}
/// Half-away-from-zero at the decimal midpoint, without a relative tie bias.
pub fn round_to_tick(price: f64) -> f64 {
    let magnitude = price.abs();
    // At and above 2^49, the float spacing (0.125) exceeds either tick.
    if magnitude >= (1_u64 << 49) as f64 {
        return price;
    }
    let ticks_per_point = if price < 3.0 { 20.0 } else { 10.0 };
    let whole = magnitude.floor();
    let lower = ((magnitude - whole) * ticks_per_point).floor();
    let midpoint = whole + (lower + 0.5) / ticks_per_point;
    let ticks = lower + if magnitude >= midpoint { 1.0 } else { 0.0 };
    (whole + ticks / ticks_per_point).copysign(price)
}
