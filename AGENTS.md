# AGENTS.md

Guidance for AI coding agents working on this repository. Follow these rules;
they are project law, not suggestions.

## What this project is

`spx-option-synth` is a small, open-source, self-hosted Rust server
(`jussirantala/spx-option-synth`) that generates **synthetic, theoretical**
SPX option OHLC candles. It prices European options with
Black-Scholes-Merton and derives volatility from user-provided VIX data
(raw, DTE interpolation, DTE blend, or fixed IV), with a configurable
moneyness skew model.

What it is **not** — never let an agent drift past these:

- **SPX only.** No other underlyings, no ticker parameter.
- **Theoretical prices only.** The server never fetches real market data;
  the user points it at their own CSV files at startup.
- **No data upload, no persistence** beyond in-memory state loaded at startup.
- **Not financial advice.** Do not add wording that implies the candles are
  quotes, fills or investment recommendations.

## Repository layout

- `src/pricing.rs` — Black-Scholes-Merton, greeks, normal cdf/pdf.
- `src/expiry.rs` — settlement times (AM/PM), time to maturity.
- `src/volatility.rs` — volatility methods (vix-raw, DTE interpolation,
  DTE blend, fixed) and moneyness skew.
- `src/data/` — CSV loaders, validation, as-of lookups, RTH filtering.
- `src/candles.rs` — base-bar pricing, aggregation into output intervals,
  tick rounding.
- `src/api.rs` — axum router, handlers, errors, OpenAPI.
- `src/config.rs` — TOML config loading and defaults.
- `src/main.rs` — CLI only (arg parsing, load data, build router, serve).
- `tests/` — integration tests against the router in-process.
- `tests/fixtures/` — small synthetic CSVs generated with
  `cargo run --example gen_fixtures`. Never commit other CSVs.
- `docs/` — mdBook documentation site.
- `openspec/` — OpenSpec changes; every behaviour change starts here.
- `src/lib.rs` holds everything testable; `src/main.rs` stays thin.

## Commands

```sh
cargo build
cargo test
cargo fmt --all
cargo clippy --all-targets -- -D warnings
mdbook build docs
cargo run -- --data-dir ./data     # run the server
```

- The server binds `127.0.0.1:8080` by default and blocks: **never leave it
  running in the foreground** of your shell; background it or use a timeout.
- Router integration tests run in-process (`tower::ServiceExt::oneshot`); the CLI
  startup test uses loopback HTTP. No tests use real market data.

## Workflow

1. **OpenSpec first.** Every behaviour change — feature, fix or refactor —
   starts as a change under `openspec/changes/<name>/` with a proposal and
   spec deltas. Types/contracts first, then behaviour. Validate strictly:

   ```sh
   openspec validate <name> --strict
   ```

2. **Every spec scenario gets a test.** If a scenario has no test, the change
   is not done.
3. **Docs in the same PR.** Update `docs/` pages whenever behaviour,
   configuration keys, formulas or the API change.
4. Keep changes narrow and matching the approved OpenSpec design; do not
   invent scope.

## Commits

Conventional Commits, enforced by `.githooks/commit-msg` and the `commits`
CI job. Subject max 100 chars; allowed types: `feat`, `fix`, `docs`, `test`,
`refactor`, `perf`, `build`, `ci`, `chore`, `revert`, `style`; optional
lowercase scope. `!` marks a breaking change.

```
feat(data): load VIX as-of
fix(candles): clamp low to min of open and close
feat(api)!: drop /v1/quotes endpoint
chore: bump utoipa to 5
```

Merge commits and `fixup!`/`squash!` are exempt. Pull requests target `main`
only.

## Hard rules

- PRs to `main` only; CI must pass.
- Never commit `*.csv` or `*.parquet` outside `tests/fixtures/`. The repo
  ships no market data.
- LF line endings for all files.
- Enable the hooks once per clone: `git config core.hooksPath .githooks`
  (runs fmt check, clippy `-D warnings`, tests, and the commit-msg check).
- Keep dependencies minimal; each new crate needs a reason stated in the
  OpenSpec change.
- Do not edit `openspec/` files outside an approved change; do not skip
  `openspec validate --strict`.