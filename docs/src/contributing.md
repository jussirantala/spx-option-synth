# Contributing

Contributions are welcome. They are made under the [Contributor License Agreement](https://github.com/jussirantala/spx-option-synth/blob/main/CLA.md); see [Licensing](./licensing.md).

## Source and build

Source repository: <https://github.com/jussirantala/spx-option-synth>.

```sh
git config core.hooksPath .githooks
cargo build --release
cargo test
cargo clippy --all-targets
cargo fmt --check
```

The project targets edition 2024 (a recent stable Rust toolchain).

## How to contribute

1. Open an issue first for anything larger than a small fix, describing the change and its
   rationale.
2. Fork and create a topic branch.
3. Keep changes focused; one concept per change. If you change pricing math, update
   `docs/src/pricing-model.md` in the same commit. If you change the API, update
   `docs/src/api.md` and the OpenAPI surface. If you add a config key, update
   `config.example.toml` and `docs/src/configuration.md`.
4. Add or update tests for behaviour you change; the pricing and data specs are covered by tests
   that check formulas against reference values.
5. Run the commands above (`cargo build --release`, `cargo test`, `cargo clippy --all-targets`,
   `cargo fmt --check`) and make them pass.
6. Open a pull request describing what changed and why, and link the issue.

## Documentation

The mdBook source lives in `docs/` (`docs/src/*.md`). If `mdbook` is installed
(`cargo install mdbook`), build the site locally with:

```sh
mdbook build docs
```

and preview with `mdbook serve docs`. The generated `docs/book/` output is not committed.

## Data

Do not commit market data to the repository — the repo ships none. The repo's .gitignore ignores
data/ and CSV files outside tests/fixtures; keep your data outside the checkout anyway.

## License and CLA

By contributing, you license your contribution under the terms of `CLA.md` (adapted from the Apache
Individual CLA v2.2), which lets the author offer the project under AGPL-3.0-only and under a
commercial licence. Accept it by ticking "I have read and agree to CLA.md" in the pull request
template. You keep the copyright in your contribution.
