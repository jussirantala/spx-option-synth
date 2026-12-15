use proptest::prelude::*;
use spx_option_synth::{expiry::*, pricing::*, types::*, volatility::*};
fn input() -> PricingInputs {
    PricingInputs {
        spot: 42.0,
        strike: 40.0,
        rate: 0.1,
        dividend: 0.0,
        volatility: 0.2,
        ttm_years: 0.5,
        right: Right::Call,
    }
}
fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} != {b}");
}
#[test]
fn textbook_and_normal_references() {
    let mut i = input();
    near(bsm_price(&i), 4.7594, 1e-4);
    i.right = Right::Put;
    near(bsm_price(&i), 0.8086, 1e-4);
    for (x, p) in [
        (0.0, 0.5),
        (1.0, 0.8413447460685429),
        (2.0, 0.9772498680518208),
        (3.0, 0.9986501019683699),
        (-1.0, 0.15865525393145707),
    ] {
        near(normal_cdf(x), p, 1e-15);
    }
    near(erfc(2.0), 0.004677734981047266, 1e-16);
}
#[test]
fn settlement_and_floor() {
    use chrono::NaiveDate;
    let date = |s| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
    assert_eq!(
        settlement_instant(date("2024-03-15"), Settlement::Pm).to_rfc3339(),
        "2024-03-15T20:00:00+00:00"
    );
    assert_eq!(
        settlement_instant(date("2024-01-19"), Settlement::Am).to_rfc3339(),
        "2024-01-19T14:30:00+00:00"
    );
    assert!(is_third_friday(date("2024-03-15")));
    assert!(!is_third_friday(date("2024-03-22")));
    near(time_to_maturity(100, 100, 0.0001), 0.0001, 0.0);
    near(time_to_maturity(200, 100, 0.0001), 0.0001, 0.0);
    near(time_to_maturity(0, 86_400_000, 0.0001), 1.0 / 365.25, 1e-15);
}
#[test]
fn volatility_methods_skew_and_rounding() {
    let mut c = ModelConfig::default();
    near(
        base_volatility(Some(20.0), None, 15.0 / 365.25, &c).unwrap(),
        0.1 + 0.1 * 0.5_f64.sqrt(),
        1e-12,
    );
    near(
        base_volatility(Some(20.0), None, 60.0 / 365.25, &c).unwrap(),
        0.2 * 2_f64.sqrt(),
        1e-12,
    );
    c.vol_method = VolMethod::VixRaw;
    near(
        base_volatility(Some(20.0), None, 0.1, &c).unwrap(),
        0.2,
        1e-12,
    );
    c.vol_method = VolMethod::VixDteInterpolation;
    near(
        base_volatility(Some(20.0), None, 15.0 / 365.25, &c).unwrap(),
        0.2 * 0.5_f64.sqrt(),
        1e-12,
    );
    assert_eq!(
        base_volatility(None, Some(0.25), 0.1, &c),
        Err(VolatilityError::MissingVix)
    );
    c.vol_method = VolMethod::Fixed;
    near(
        base_volatility(Some(99.0), Some(0.25), 0.1, &c).unwrap(),
        0.25,
        0.0,
    );
    assert_eq!(
        base_volatility(None, None, 0.1, &c),
        Err(VolatilityError::MissingIv)
    );
    near(base_volatility(None, Some(0.3), 0.1, &c).unwrap(), 0.3, 0.0);
    near(skew_factor(Right::Put, 100.0, 90.0, 15.0, &c), 1.05, 1e-15);
    for (right, k) in [
        (Right::Put, 100.0),
        (Right::Put, 110.0),
        (Right::Call, 100.0),
        (Right::Call, 90.0),
    ] {
        near(skew_factor(right, 100.0, k, 15.0, &c), 1.0, 0.0);
    }
    near(
        adjusted_volatility(0.2, skew_factor(Right::Call, 100.0, 1000.0, 100.0, &c), &c),
        0.01,
        0.0,
    );
    c.skew_enabled = false;
    near(skew_factor(Right::Put, 100.0, 90.0, 15.0, &c), 1.0, 0.0);
    for (p, r) in [
        (2.12, 2.1),
        (2.98, 3.0),
        (12.34, 12.3),
        (2.125, 2.15),
        (-2.125, -2.15),
    ] {
        near(round_to_tick(p), r, 1e-13);
    }
}
proptest! {
 #[test]
 fn parity_and_monotonicity(s in 20.0..200.0, k in 20.0..200.0, r in -0.02..0.15, q in 0.0..0.05, vol in 0.1..0.8, t in 0.05..3.0) {
 let mut i=PricingInputs{spot:s,strike:k,rate:r,dividend:q,volatility:vol,ttm_years:t,right:Right::Call};
 let call=bsm_price(&i); i.right=Right::Put; let put=bsm_price(&i);
 near(call-put,s*(-q*t).exp()-k*(-r*t).exp(),1e-9*s.max(k));
 i.spot+=0.01; prop_assert!(bsm_price(&i)<=put+1e-12); i.right=Right::Call; prop_assert!(bsm_price(&i)>=call-1e-12);
 i.spot=s; i.volatility+=0.001; prop_assert!(bsm_price(&i)>=call-1e-12);
 }
 #[test]
 fn greeks_central_differences(s in 80.0..120.0,k in 90.0..110.0,vol in 0.2..0.6,t in 0.3..2.0,put in any::<bool>()) {
 let i=PricingInputs{spot:s,strike:k,volatility:vol,ttm_years:t,right:if put {Right::Put} else {Right::Call},rate:0.04,dividend:0.015};
 let g=greeks(&i); let h=0.01;
 let up=bsm_price(&PricingInputs{spot:s+h,..i}); let dn=bsm_price(&PricingInputs{spot:s-h,..i});
 near(g.delta,(up-dn)/(2.0*h),g.delta.abs()*1e-4);
 near(g.gamma,(up-2.0*bsm_price(&i)+dn)/(h*h),g.gamma.abs()*1e-4);
 let h=1e-5;
 near(g.vega,(bsm_price(&PricingInputs{volatility:vol+h,..i})-bsm_price(&PricingInputs{volatility:vol-h,..i}))/(2.0*h*100.0),g.vega.abs()*1e-4);
 near(g.theta,(bsm_price(&PricingInputs{ttm_years:t-h,..i})-bsm_price(&PricingInputs{ttm_years:t+h,..i}))/(2.0*h*365.0),g.theta.abs()*1e-4);
 near(g.volatility,vol,0.0);
 }
}

#[test]
fn configurable_skew_buckets_and_threshold() {
    let mut c = ModelConfig::default();
    for (days, beta) in [
        (1.0, 0.15),
        (7.0, 0.3),
        (30.0, 0.5),
        (90.0, 0.7),
        (91.0, 1.0),
    ] {
        near(
            skew_factor(Right::Put, 100.0, 90.0, days, &c),
            1.0 + beta * 0.1,
            1e-15,
        );
        near(
            skew_factor(Right::Call, 100.0, 110.0, days, &c),
            1.0 - beta * 0.05,
            1e-15,
        );
    }
    c.bucket_edges = [2.0, 4.0, 8.0, 16.0];
    c.put_betas = [1.0, 2.0, 3.0, 4.0, 5.0];
    near(skew_factor(Right::Put, 100.0, 90.0, 5.0, &c), 1.3, 1e-15);
    c.blend_threshold_days = 60.0;
    near(
        base_volatility(Some(20.0), None, 60.0 / 365.25, &c).unwrap(),
        0.2,
        1e-15,
    );
    c.min_volatility = 0.05;
    near(adjusted_volatility(0.0, 1.0, &c), 0.05, 0.0);
}

#[test]
fn extreme_volatility_does_not_overflow_the_squared_term() {
    let i = PricingInputs {
        spot: 100.0,
        strike: 90.0,
        rate: 0.0,
        dividend: 0.0,
        volatility: 1e200,
        ttm_years: 1.0,
        right: Right::Call,
    };
    assert_eq!(bsm_price(&i), 100.0);
    assert_eq!(
        bsm_price(&PricingInputs {
            right: Right::Put,
            ..i
        }),
        90.0
    );
    let i = PricingInputs {
        spot: 1e-300,
        strike: 1e300,
        volatility: 1e3,
        ..i
    };
    assert_eq!(bsm_price(&i), i.spot);
}

#[test]
fn decimal_tick_ties_and_adjacent_values() {
    for (tie, lower, upper) in [
        (2.125_f64, 2.10, 2.15),
        (2.975, 2.95, 3.00),
        (12.35, 12.30, 12.40),
        (99_999.95, 99_999.90, 100_000.0),
    ] {
        assert_eq!(round_to_tick(tie.next_down()), lower);
        assert_eq!(round_to_tick(tie), upper);
        assert_eq!(round_to_tick(tie.next_up()), upper);
    }
    assert_eq!(round_to_tick(f64::MAX), f64::MAX);
}
