# Contributing

Issues and pull requests are welcome. For anything larger than a small fix, open an issue first so we can agree on the approach.

## Setup

```bash
rustup show active-toolchain || rustup toolchain install
cargo build --release
```

## Checks

CI runs these, so run them before you open a pull request.

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --release
cargo run --locked --release -- reproduce --fast
git diff --exit-code -- results/smoke
```

## What a change needs

- A test. Book and engine changes should keep the property tests against the brute force model passing.
- Do not commit exchange data. `scripts/fetch_data.sh` and `fetch_data.ps1` download the sample day.
- A speed claim comes with `agora bench` output and the machine it ran on.


Contributions are released under the licence in [LICENSE](LICENSE).
