# Contributing to StellarTarget Contract

Thanks for your interest in contributing. This repo is the Soroban smart contract for StellarTarget — written in Rust, deployed on the Stellar blockchain.

## Getting Started

You'll need Rust and the Soroban CLI installed:

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add wasm target
rustup target add wasm32-unknown-unknown

# Install Soroban CLI
cargo install --locked soroban-cli
```

Then clone and build:
```bash
git clone https://github.com/stellartarget/stellartarget-contract.git
cd stellartarget-contract
cargo build
cargo test
```

## How to Contribute

1. Browse open issues — look for `good-first-issue` or `help-wanted` labels
2. Comment on an issue to claim it before starting work
3. Fork the repo and create a branch: `git checkout -b feat/your-feature`
4. Make your changes — keep them scoped to the issue
5. Open a pull request linking the issue: `Closes #123`

## Code Style

- All contract errors must use `ContractError` — no panics
- Every public function must have a doc comment explaining parameters and return value
- New features must include unit tests in `#[cfg(test)]`

## Pull Request Requirements

- `cargo test` must pass
- `cargo build --target wasm32-unknown-unknown --release` must succeed
- Link the issue: `Closes #123`
- No breaking changes to existing function signatures without discussion

## Questions

Open a GitHub Discussion or comment on the relevant issue.
