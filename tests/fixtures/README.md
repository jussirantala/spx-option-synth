# SYNTHETIC - NOT MARKET DATA

Generate deterministically with `cargo run --example gen_fixtures` (fixed seed 61).
Includes January, the March DST weekend, and November 29 half-day (no bars
at or after 13:00 ET). March 11 has a full minute session; other sessions are sparse. Pre/post-market rows
exercise filtering; daily/ pairs minute SPX with daily VIX. no-vix/ has only SPX. Friday yield rows
exercise weekend lookback. No holiday/early-close calendar is implied.
