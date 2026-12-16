## Summary

<!-- What does this PR change and why? -->

## Linked OpenSpec change

<!-- Path of the OpenSpec change under openspec/changes/, e.g. openspec/changes/<name> -->

## How it was tested

<!-- Commands run, fixtures used, manual verification -->

## Checklist

- [ ] I have read and agree to [CLA.md](https://github.com/jussirantala/spx-option-synth/blob/main/CLA.md)
- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --all-targets -- -D warnings` passes
- [ ] `cargo test` passes
- [ ] Tests added for new behaviour
- [ ] Docs updated (README, docs/, config.example.toml)
- [ ] No real market data committed (fixtures are synthetic)
- [ ] `openspec validate <change-name> --strict` passes
- [ ] All commit subjects follow Conventional Commits (e.g. `feat(data): load VIX as-of`)