# StellarTarget Contract

The Soroban smart contract for StellarTarget — an open-source Stellar blockchain time capsule. Written in Rust, deployed on the Stellar blockchain.

This contract is the trust layer of the system. It holds locked funds, stores optional messages on-chain, enforces unlock timestamps, and controls who can claim. No backend or frontend can override it.

## How it fits together

```
stellartarget-contract  ← this repo — enforces all rules on-chain
stellartarget-backend   ← Node.js/Express API — indexes metadata, serves shareable links
stellartarget-app       ← Next.js frontend — submits transactions and reads state via RPC
```

## Prerequisites

- [Rust](https://rustup.rs/) (stable)
- `wasm32-unknown-unknown` target
- [Soroban CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli)

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked stellar-cli --features opt
```

## Setup

```bash
git clone https://github.com/stellartarget/stellartarget-contract.git
cd stellartarget-contract
cp .env.example .env
```

## Building

```bash
cargo build
```

Release WASM (required for deployment):

```bash
cargo build --target wasm32-unknown-unknown --release
```

## Testing

```bash
cargo test
```

## Deploying to testnet

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/stellartarget_contract.wasm \
  --source <your-account> \
  --network testnet
```

The command prints the deployed contract ID. Set that as `NEXT_PUBLIC_CONTRACT_ID` in the frontend and note it for any direct CLI invocations.

## Contract Functions

### `create_capsule`

Lock funds and/or a message with a future unlock date.

| Parameter | Type | Description |
|---|---|---|
| `creator` | `Address` | Must sign the transaction |
| `recipient` | `Address` | Address that can claim after unlock |
| `unlock_timestamp` | `u64` | Unix epoch seconds — must be in the future |
| `xlm_amount` | `i128` | XLM in stroops (1 XLM = 10,000,000 stroops) |
| `usdc_amount` | `i128` | USDC in smallest denomination |
| `message` | `Option<String>` | Optional personal message (max 500 chars) |
| `xlm_contract` | `Option<Address>` | Required if `xlm_amount > 0` |
| `usdc_contract` | `Option<Address>` | Required if `usdc_amount > 0` |

Returns the 32-byte capsule ID.

### `get_capsule`

Read-only fetch of capsule data including the message. Called directly via Soroban RPC by the frontend.

### `claim_capsule`

Transfer locked funds to the recipient after the unlock date. Recipient must sign.

## Error Codes

| Code | Meaning |
|---|---|
| `1` | `AlreadyClaimed` |
| `2` | `NotYetUnlocked` |
| `3` | `Unauthorized` |
| `4` | `InvalidUnlockTime` |
| `5` | `EmptyCapsule` |
| `6` | `CapsuleNotFound` |
| `7` | `InvalidRecipient` |

## Environment Variables

| Variable | Required | Description |
|---|---|---|
| `NETWORK` | Yes | `testnet` or `mainnet` — used for CLI commands and RPC targeting |

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md).
