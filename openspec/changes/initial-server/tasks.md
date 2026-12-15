## 1. Scaffold

- [x] 1.1 `cargo init --lib` + `src/main.rs` binary `spx-option-synth`; edition 2024; stable toolchain (CI via dtolnay/rust-toolchain; local toolchain file omitted by approved direction to preserve working GNU host); `.gitignore` (target/, data/, *.local.toml); `.gitattributes` with `* text=auto eol=lf`
- [x] 1.2 LICENSE = GNU AGPL-3.0 text, `Cargo.toml` `license = "AGPL-3.0-only"`, CLA.md, README dual-license section, `api.source_url` in /v1/data and OpenAPI; no MIT/Apache files (owner decision 2026-12-15: AGPL-3.0 + commercial license)
- [ ] 1.3 `.githooks/pre-commit` (fmt --check, clippy --all-targets -D warnings, test) and CONTRIBUTING.md explaining `git config core.hooksPath .githooks`
- [ ] 1.4 `.github/pull_request_template.md`, `.github/CODEOWNERS` (`* @jussirantala`)
- [ ] 1.5 Commit: "scaffold"

## 2. Pricing core (types first)

- [x] 2.1 Types: `Right`, `Settlement`, `VolMethod`, `PricingInputs`, `Greeks`, `ModelConfig` (all knobs from design.md, serde, defaults = option-bot values)
- [x] 2.2 `pricing`: erfc / normal CDF / PDF, BSM price, greeks
- [x] 2.3 `expiry`: settlement instant (chrono-tz America/New_York), time to maturity with floor
- [x] 2.4 `volatility`: the four methods, skew with configurable buckets and tables, min_volatility floor
- [x] 2.5 Tick rounding
- [x] 2.6 Unit tests for every scenario in `specs/option-pricing`, plus proptest: put-call parity, call price increasing in S and in sigma, put decreasing in S, greeks vs finite differences
- [x] 2.7 Commit: "pricing core"

## 3. Market data

- [x] 3.1 Types: `Bar`, `Series`, `YieldTable`, `MarketData`, `DataConfig`
- [x] 3.2 CSV loaders with validation errors naming file and line; RTH filter with dropped count; base-step detection / override
- [x] 3.3 As-of lookups: VIX (staleness), rates (ln(1+y/100)), dividends, lookback and defaults
- [x] 3.4 Fixture generator `scripts/gen_fixtures.rs` (a `cargo run --example gen_fixtures`, seeded, no new runtime deps) writing tiny synthetic spx/vix/treasury/dividend CSVs to `tests/fixtures/` (include a DST week, a half-day, a weekend, pre/post-market rows and a daily-VIX variant); `tests/fixtures/README.md` says SYNTHETIC — NOT MARKET DATA
- [x] 3.5 Unit tests for every scenario in `specs/market-data`
- [x] 3.6 Commit: "market data"

## 4. Candles and API

- [x] 4.1 Types: `CandleRequest`, `Candle`, `CandleResponse`, `ApiError` (codes from specs)
- [x] 4.2 Base-bar pricing (4 points, max/min) and session-aligned aggregation; interval parser
- [x] 4.3 axum router builder taking shared state; `/v1/candles` (JSON + CSV), `/v1/data`, `/healthz`, `/openapi.json`, `/docs` (utoipa)
- [x] 4.4 `config` (TOML, every key optional), `config.example.toml` documenting all keys and defaults; CLI (`--data-dir`, `--config`, `--bind`); tracing logs
- [x] 4.4a CLI flags also from env (`SPX_SYNTH_DATA_DIR`, `SPX_SYNTH_CONFIG`, `SPX_SYNTH_BIND`, `SPX_SYNTH_LOG`; clap `env` feature), `print-config` subcommand printing the full default config as TOML; tests for the round trip and env handling
- [x] 4.5 Integration tests (`tests/api.rs`, in-process via `tower::ServiceExt::oneshot`) for every scenario in `specs/candle-api`, plus a proptest on the OHLC invariant and the 1m→5m aggregation consistency
- [x] 4.6 Commit: "candles api"

## 5. Docs, CI, packaging

- [x] 5.1 README: what it is, disclaimer (theoretical prices, not market data, not financial advice), quick start, link to docs site
- [x] 5.2 mdBook in `docs/`: introduction, quick start, data format, free data sources (Cboe VIX history, FRED SP500 / VIXCLS / DGS1MO / DGS3MO, US Treasury yield curve, and that free intraday SPX does not exist — bring your own from a broker or vendor) with each source's terms summarised and linked and a note that users must check them, pricing model with every formula from design.md, configuration reference, API reference with curl examples, limitations (incl. VIX bar-close look-ahead and the differences from option-bot)
- [x] 5.3 `.github/workflows/ci.yml` (ubuntu: fmt, clippy -D warnings, test; job names stable: `fmt`, `clippy`, `test`), `.github/workflows/docs.yml` (mdBook build + deploy to Pages on push to main)
- [ ] 5.4 Multi-stage Dockerfile (data dir mounted as a volume) and `.dockerignore`
- [ ] 5.5 Commit: "docs ci docker"
- [x] 5.6 AGENTS.md (purpose, layout, commands, OpenSpec workflow, conventional commits, no market data, SPX only, disclaimer, keep docs in sync) and CLAUDE.md containing `@AGENTS.md`
- [x] 5.7 `.githooks/commit-msg` enforcing Conventional Commits; CI job `commits` checking every PR commit; CONTRIBUTING.md and the PR template mention it
- [x] 5.8 Final `.gitignore` per the "Ignore rules" requirement; verify with `git check-ignore`
- [x] 5.10 `.github/workflows/release.yml` per the "GitHub Releases" requirement; docs page `docs/src/releases.md` (download, verify checksum, run, how maintainers cut a release)
- [x] 5.9 Before the first push, rewrite the unpushed history so every commit on main is a conventional commit

## 6. Publish (after the code review is clean)

- [ ] 6.1 Push `main` to `origin`
- [ ] 6.2 Enable Pages with the Actions build type
- [ ] 6.3 Branch protection on `main`: PRs required (1 approval, code-owner review), required checks `fmt`, `clippy`, `test`, no force push, no deletion, admins may bypass
- [ ] 6.4 Check that CI and the docs deploy are green and the Pages URL loads
