# Solana Piggy Bank

A Solana smart contract built with Anchor that implements a savings vault. Users can create a piggy bank, deposit SOL, and withdraw once they reach their savings goal or the unlock time passes.

## Deployed

- **Network:** Devnet
- **Program ID:** `E8VUk3V2fH5g5xdj6FR1wC3fEeLpFv6airSwBEigzW6c`
- **Explorer:** [View on Solana Explorer](https://explorer.solana.com/address/E8VUk3V2fH5g5xdj6FR1wC3fEeLpFv6airSwBEigzW6c?cluster=devnet)

## How It Works

Each user gets two PDAs:

- **PiggyBank** (`["piggy", user]`) — stores account state (goal, saved amount, unlock time)
- **Vault** (`["vault", user]`) — holds the deposited SOL

### Instructions

| Instruction | Description |
|---|---|
| `initialize(goal_amount, unlock_timestamp)` | Create a new piggy bank with a savings goal and unlock date |
| `deposit(amount)` | Deposit SOL into the vault |
| `withdraw()` | Withdraw all SOL (only if goal reached OR unlock time passed) |
| `close()` | Close the piggy bank account and reclaim rent (must withdraw first) |

## Project Structure

```
programs/piggy_bank/src/
├── lib.rs                 # Program entrypoint
├── state.rs               # PiggyBank account struct
├── errors.rs              # Custom error codes
└── instructions/
    ├── mod.rs
    ├── initialize.rs      # Create piggy bank + vault PDAs
    ├── deposit.rs         # Transfer SOL to vault
    ├── withdraw.rs        # Withdraw from vault (with conditions)
    └── close.rs           # Close piggy bank account
tests/
└── piggy_bank.ts          # Anchor test suite
```

## Setup

```bash
# Install dependencies
npm install

# Build
anchor build

# Deploy to devnet
anchor deploy --provider.cluster devnet
```

## Running Tests

The test suite in `tests/piggy_bank.ts` expects a local validator and the program
to be available at the localnet program ID from `Anchor.toml`.

### Option 1: Standard Anchor flow

Use this if your local Anchor/Solana toolchain is fully installed:

```bash
anchor test
```

### Option 2: Manual local-validator flow

Use this if `anchor test` cannot build or manage the validator on your machine.

1. Start a fresh local validator:

```bash
solana-test-validator --reset
```

2. In a second terminal, deploy the built program to localnet:

```bash
solana -u http://127.0.0.1:8899 program deploy target/deploy/piggy_bank.so \
  --program-id target/deploy/piggy_bank-keypair.json
```

3. Run the TypeScript test suite against that validator:

```bash
ANCHOR_PROVIDER_URL=http://127.0.0.1:8899 \
ANCHOR_WALLET=/path/to/your/solana-wallet.json \
npx ts-mocha -p ./tsconfig.json -t 1000000 tests/**/*.ts
```

The expected result is:

```text
6 passing
```

### Notes

- `anchor build` must succeed before the manual flow so `target/deploy/piggy_bank.so`
  exists.
- If port `8899` is already in use, stop the existing validator before starting a new one.
- If Anchor reports a version mismatch, align the CLI version with the `anchor-lang`
  version used by the program.
- `ANCHOR_WALLET` should point to your local Solana keypair file.

## Tech Stack

- [Anchor](https://www.anchor-lang.com/) v0.32
- Solana CLI v3.0
- TypeScript + Mocha for testing
