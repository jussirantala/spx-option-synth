# Contributing

Contributions are welcome under the same dual license (MIT OR Apache-2.0) as the project.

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

## License

By contributing, you agree that your contributions are licensed under MIT OR Apache-2.0, at the
option of the project.