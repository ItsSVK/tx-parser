# tx-parser

Parse Solana transactions into meaningful events — no RPC required.

---

## Features

- **No RPC in core** — `parse_core` takes native Solana structs and runs fully synchronously. Safe to call from Geyser / Yellowstone stream handlers.
- **Geyser / Yellowstone compatible** — plug `VersionedTransaction` + `TransactionStatusMeta` straight in from any stream.
- **Semantic event extraction** — converts raw instruction bytes into typed, structured events.
- **Balance change tracking** — SOL and token deltas per account, expressed as raw integer strings (no floating-point).
- **Mint enrichment** — token events are enriched with the mint address and decimals derived from the transaction's own balance metadata, even for non-`Checked` instruction variants.
- **Extensible decoder system** — add support for any program (Jupiter, Raydium, etc.) by implementing a single `Decoder` trait.

---

## Workspace layout

```
tx-parser/
├── parser-core/   # Core parsing library  ← this crate
└── api-server/    # Thin Axum REST wrapper (optional)
```

---

## Quick start

### Core (no RPC, no async)

```rust
use parser_core::parse_core;
// tx: &VersionedTransaction   — from Geyser, Yellowstone, or decoded RPC response
// meta: &TransactionStatusMeta
let parsed = parse_core(&tx, &meta)?;
```

### RPC adapter (async)

```rust
// Uses RPC_URL env var; falls back to mainnet-beta
use parser_core::parse_transaction;
let parsed = parse_transaction("5xBd...").await?;

// Or supply the URL explicitly
use parser_core::parse_transaction_with_rpc;
let parsed = parse_transaction_with_rpc("5xBd...", "https://my-rpc.example.com").await?;
```

---

## Example: iterating events

```rust
let parsed = parse_core(&tx, &meta)?;

for event in &parsed.events {
    println!(
        "{} | asset={} | mint={:?} | data={}",
        event.event_type,
        event.asset_type.as_deref().unwrap_or("?"),
        event.mint,
        event.data,
    );
}
```

---

## Running the built-in example

```bash
# Set your RPC endpoint (defaults to mainnet-beta if unset)
export RPC_URL=https://my-rpc.example.com

cargo run --example parse_core -- <base58-signature>
```

---

## Example output

```json
[
  {
    "event_type": "TokenTransfer",
    "program": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
    "asset_type": "TOKEN",
    "mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
    "decimals": 6,
    "accounts": [
      "SourceTokenAccount...",
      "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
      "DestinationTokenAccount...",
      "AuthorityPubkey..."
    ],
    "data": {
      "source": "SourceTokenAccount...",
      "destination": "DestinationTokenAccount...",
      "mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
      "authority": "AuthorityPubkey...",
      "amount": "5000000",
      "decimals": 6
    }
  },
  {
    "event_type": "NativeTransfer",
    "program": "11111111111111111111111111111111",
    "asset_type": "SOL",
    "decimals": 9,
    "accounts": ["FromPubkey...", "ToPubkey..."],
    "data": {
      "from": "FromPubkey...",
      "to": "ToPubkey...",
      "lamports": "2039280",
      "decimals": 9
    }
  }
]
```

---

## Why this exists

Solana transactions are low-level: a list of compiled instructions with raw byte payloads. Understanding what actually happened — a token transfer, a mint, a SOL transfer — requires knowing each program's binary layout and then mapping accounts by index. This library does that work once so consumers (indexers, explorers, analytics pipelines) receive clean, typed events instead of raw bytes.

---

## Architecture

```
VersionedTransaction + TransactionStatusMeta
          │
          ▼
    parse_core()
          │
    ┌─────┴──────────────────────────────┐
    │  resolve_accounts                  │
    │  compute_balance_changes           │
    │  build_instruction_tree            │
    │  parse_instructions                │
    │    └─ DecoderRegistry              │
    │         ├─ SystemProgramDecoder    │
    │         ├─ TokenProgramDecoder     │
    │         ├─ AtaProgramDecoder       │
    │         └─ ComputeProgramDecoder   │
    └────────────────────────────────────┘
          │
          ▼
    ParsedTransaction
      ├─ instructions   (full CPI tree)
      ├─ balance_changes
      └─ events         ← semantic output
```

---

## Supported events

| `event_type` | Program | Instruction |
|---|---|---|
| `TokenTransfer` | SPL Token | `Transfer` (3), `TransferChecked` (12) |
| `TokenMint` | SPL Token | `MintTo` (7), `MintToChecked` (14) |
| `TokenBurn` | SPL Token | `Burn` (8), `BurnChecked` (15) |
| `NativeTransfer` | System Program | `Transfer` (2) |

Every event exposes:

| Field | Description |
|---|---|
| `event_type` | Logical event name |
| `program` | Program pubkey (base58) |
| `asset_type` | `"SOL"` or `"TOKEN"` |
| `mint` | Mint pubkey — populated from balance metadata where available |
| `decimals` | Decimal precision; always `9` for SOL |
| `accounts` | Resolved account addresses |
| `data` | Named JSON payload — no raw bytes, no floats |

---

## Adding a custom decoder

```rust
use parser_core::decoders::{Decoder, DecoderRegistry};
use parser_core::{ParsedEvent, ParsedInstruction};
use solana_sdk::instruction::CompiledInstruction;

struct JupiterDecoder;

impl Decoder for JupiterDecoder {
    fn program_id(&self) -> &str {
        "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4"
    }

    fn decode_instruction(
        &self,
        instruction: &CompiledInstruction,
        accounts: &[String],
    ) -> Option<ParsedInstruction> {
        None // implement per-instruction decoding here
    }

    fn decode_event(
        &self,
        instruction: &CompiledInstruction,
        accounts: &[String],
    ) -> Option<ParsedEvent> {
        None // emit a semantic event here
    }
}

let mut registry = DecoderRegistry::new();
registry.register(Box::new(JupiterDecoder));
```

---

## Limitations

- Only SPL Token Program (v1) and System Program are decoded into semantic events. Token-2022, Jupiter, Raydium, and other DeFi programs are recognised by name but not semantically decoded.
- Multi-token edge cases (e.g. a single instruction touching many mints) may produce only one event.
- Mint enrichment uses the transaction's own balance-change metadata — it cannot resolve a mint that does not appear in pre/post token balances.
- `parse_core` sets `signature`, `slot`, and `block_time` to empty/zero defaults; the caller is expected to fill these in (the RPC adapter does this automatically).

---

## Roadmap

- [ ] Swap events (Jupiter, Raydium, Orca)
- [ ] NFT / Metaplex transfer events
- [ ] Token-2022 instruction decoding
- [ ] Event normalization across DEX protocols
- [ ] Geyser plugin example

---

## Running tests

```bash
cargo test -p parser-core
```

---

## API server

```bash
export RPC_URL=https://my-rpc.example.com
cargo run -p api-server
# POST http://localhost:3000/parse-tx  { "signature": "..." }
```
