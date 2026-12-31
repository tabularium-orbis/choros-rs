# Contributing to choros-rs

Report implementation bugs here. Send [source data corrections](https://github.com/tabularium-orbis/choros/issues/new?template=data_correction.yml)
upstream so all three libraries receive the fix.

## Pull requests

Keep changes focused and include regression tests for fixes. Use the Rust toolchain with rustfmt and Clippy.

```sh
cargo run --locked -p choros-gen -- --check
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo clippy --locked --all-targets --features serde -- -D warnings
cargo test --locked --features serde
```

## Commits and PR titles

Use [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/)
for the PR title and each non-merge commit. CI checks both. Write
`type(scope): description` with an optional lowercase scope. Add `!` before
the colon for a breaking change.

Use `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`,
`chore` or `revert`. Prefer the affected catalog or component as the scope.

- `feat(names): add localized country lookups`
- `fix(timezone): resolve legacy aliases`
- `chore(release): prepare the next release`

Fill in the PR template and report which checks you ran. Mark inapplicable
items as N/A and explain why.
