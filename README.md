# tx-parser

`tx-parser` is a Rust workspace for turning raw Solana transactions into structured, application-friendly data.

Instead of working directly with compiled instruction bytes, account indexes, and balance metadata, this project gives you:

- decoded instructions
- semantic events such as token transfers and SOL transfers
- SOL and token balance diffs
- explorer-style transaction metadata
- an optional HTTP API on top of the core parser

The workspace currently contains two crates:

```text
tx-parser/
├── parser-core/   # reusable parsing library
└── api-server/    # Axum wrapper around parser-core
```

## What This Project Does

At a high level, the project parses a Solana transaction into a `ParsedTransaction` with four main outputs:

1. `instructions`
   A decoded view of the transaction's top-level instructions plus recorded inner instructions.

2. `events`
   Higher-level semantic actions such as:
   - `NativeTransfer`
   - `TokenTransfer`
   - `TokenMint`
   - `TokenBurn`

3. `balance_changes`
   Per-account SOL and SPL token balance changes using raw integer strings, so no floating-point precision is lost.

4. `transaction_metadata`
   Helpful metadata like fees, transaction version, compute units consumed, and reserved compute unit limit when present.

This is useful for indexers, analytics systems, explorers, stream processors, and backends that want structured transaction meaning instead of raw Solana wire data.

## Why It Exists

Solana transactions are compact and low-level:

- instructions reference accounts by index, not by address
- instruction payloads are raw bytes
- token transfer instructions often do not include the mint in the payload
- address lookup tables can extend the effective account list
- inner instructions are stored separately from outer instructions

This project handles that translation work and returns a consistent structure that downstream code can consume directly.

## Workspace Overview

### `parser-core`

This is the main library.

It exposes:

- `parse_core(&VersionedTransaction, &TransactionStatusMeta)`
  Pure parsing from native Solana types. No RPC required.

- `parse_transaction(signature)`
  Fetches a transaction from RPC using `RPC_URL` or the Solana mainnet default, then delegates to `parse_core`.

- `parse_transaction_with_rpc(signature, rpc_url)`
  Same as above, but uses an explicit RPC endpoint.

### `api-server`

This is a small Axum service that exposes the parser over HTTP.

- route: `POST /parse-tx`
- input: `{ "signature": "..." }`
- output: the same parsed structure returned by `parser-core`

## How The Parser Works

The core parsing path lives in [`parser-core/src/lib.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/lib.rs).

`parse_core` does the following:

```text
VersionedTransaction + TransactionStatusMeta
        |
        v
resolve_accounts
        |
        v
compute_balance_changes
        |
        v
build_instruction_tree
        |
        v
parse_instructions via DecoderRegistry
        |
        v
build transaction_metadata
        |
        v
ParsedTransaction
```

### 1. Resolve the full account list

Implemented in [`parser-core/src/parser/account_resolver.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/parser/account_resolver.rs).

The parser combines:

- static message account keys
- loaded writable addresses from address lookup tables
- loaded readonly addresses from address lookup tables

This produces one flat account list that matches the index space used by compiled instructions.

Without this step, a program ID index or account index in a v0 transaction cannot be resolved correctly.

### 2. Compute balance diffs

Implemented in [`parser-core/src/parser/balance_diff.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/parser/balance_diff.rs).

The parser computes:

- SOL balance differences from `pre_balances` and `post_balances`
- SPL token balance differences from `pre_token_balances` and `post_token_balances`

Important implementation details:

- token math uses integer arithmetic only
- token changes are returned as raw integer strings like `"+5000000"`
- a human-readable `ui_amount` is also generated for token changes
- SOL diffs are returned in lamports

This is also the data source used later for token event enrichment.

### 3. Reattach recorded inner instructions

Implemented in [`parser-core/src/parser/instruction_tree.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/parser/instruction_tree.rs).

Solana stores inner instructions separately from the outer message instructions. This parser groups them by outer instruction index and attaches them under the corresponding top-level instruction.

Current behavior:

- top-level instructions are preserved in order
- recorded inner instructions are attached to their parent outer instruction
- inner instructions are not rebuilt into a deeper stack-height-aware CPI tree

So the output is tree-shaped, but today it is best described as:

- outer instructions
- each outer instruction has a list of recorded inner instructions

### 4. Decode instructions and emit events

Implemented in [`parser-core/src/parser/instruction_parser.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/parser/instruction_parser.rs).

For each instruction node, the parser:

- resolves the program ID
- resolves the instruction's account addresses
- asks the `DecoderRegistry` for a structured instruction decode
- asks the same decoder for a semantic event, if the instruction should emit one
- falls back to `instruction_type = "Unknown"` with raw base64 data when no decoder matches

Built-in decoders are registered in [`parser-core/src/decoders/registry.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/decoders/registry.rs).

### 5. Enrich token events using balance metadata

One of the more useful details in this project is token event enrichment.

Some SPL Token instructions, especially plain `Transfer`, do not carry enough information in the instruction bytes to tell you the mint and decimals directly. The parser works around that by building an `account -> (mint, decimals)` lookup from token balance changes and then enriching the emitted `ParsedEvent`.

That logic lives in [`parser-core/src/parser/instruction_parser.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/parser/instruction_parser.rs).

This means:

- a plain token transfer can still end up with `event.mint` and `event.decimals`
- the top-level event envelope is enriched
- the `data` payload is not fully rewritten for every event type, so enrichment is most reliable in the event's top-level `mint` and `decimals` fields

### 6. Build transaction metadata

`parse_core` also builds `transaction_metadata` with:

- confirmation status
- confirmations
- recent blockhash
- fee in lamports
- fee formatted as SOL string
- compute units consumed
- reserved compute units, derived from a top-level Compute Budget `SetComputeUnitLimit` instruction if present
- transaction version

## RPC Flow

The RPC adapter is implemented in [`parser-core/src/rpc/fetch_transaction.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/rpc/fetch_transaction.rs).

It:

1. calls Solana `getTransaction`
2. requests Base64 transaction encoding
3. decodes the returned transaction bytes into `VersionedTransaction`
4. converts RPC UI metadata into `TransactionStatusMeta`
5. reconstructs account keys and inner instructions so the core parser can operate on native types

Then [`parse_transaction_with_rpc`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/lib.rs) calls `parse_core` and fills in RPC-only fields:

- `signature`
- `slot`
- `block_time`
- `transaction_metadata.transaction_cost_units`

## Data Model

The output models live in:

- [`parser-core/src/models/parsed_transaction.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/models/parsed_transaction.rs)
- [`parser-core/src/models/parsed_instruction.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/models/parsed_instruction.rs)
- [`parser-core/src/models/parsed_event.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/models/parsed_event.rs)

### `ParsedTransaction`

Main fields:

| Field | Meaning |
|---|---|
| `signature` | Base58 signature. Empty when using `parse_core` directly. |
| `slot` | Slot number. `0` when using `parse_core` directly. |
| `block_time` | Optional Unix timestamp from RPC. |
| `success` | Whether the transaction status is OK. |
| `transaction_metadata` | Fee, version, compute, and blockhash metadata. |
| `instructions` | Decoded top-level instructions plus attached inner instructions. |
| `balance_changes` | Per-account SOL and token diffs. |
| `events` | Semantic events extracted by decoders. |

### `ParsedInstruction`

Each instruction contains:

- `program`
- `program_name`
- `accounts`
- `instruction_type`
- `data`
- `inner`

If the parser does not know how to decode a program instruction, `instruction_type` becomes `"Unknown"` and `data` contains raw base64-encoded instruction bytes.

### `ParsedEvent`

Each event contains:

- `event_type`
- `program`
- `accounts`
- `data`
- optional `asset_type`
- optional `mint`
- optional `decimals`

## Supported Decoding Today

### Semantic events

These events are currently emitted:

| Event | Program | Instruction variants |
|---|---|---|
| `NativeTransfer` | System Program | `Transfer` |
| `TokenTransfer` | SPL Token Program | `Transfer`, `TransferChecked` |
| `TokenMint` | SPL Token Program | `MintTo`, `MintToChecked` |
| `TokenBurn` | SPL Token Program | `Burn`, `BurnChecked` |

### Structured instruction decoding

These programs are currently decoded into named instruction types:

| Program | What is decoded |
|---|---|
| System Program | `CreateAccount`, `Assign`, `Transfer`, `CreateAccountWithSeed`, `AdvanceNonceAccount`, `WithdrawNonceAccount`, `InitializeNonceAccount`, `AuthorizeNonceAccount`, `Allocate`, `AllocateWithSeed`, `AssignWithSeed`, `TransferWithSeed`, `UpgradeNonceAccount` |
| SPL Token Program | common SPL Token discriminators including transfer, mint, burn, approve, freeze/thaw, sync native, initialize variants, and checked variants |
| Associated Token Account Program | `Create`, `CreateIdempotent`, `RecoverNested` |
| Compute Budget Program | `RequestHeapFrame`, `SetComputeUnitLimit`, `SetComputeUnitPrice`, `SetLoadedAccountsDataSizeLimit` |

Programs without a decoder are still surfaced in the instruction list, but as `Unknown`.

## Usage

### 1. Parse already-decoded native Solana types

Use this when you already have a `VersionedTransaction` and `TransactionStatusMeta`, such as from:

- Geyser plugins
- Yellowstone streams
- your own RPC ingestion layer

```rust
use parser_core::parse_core;
use solana_sdk::transaction::VersionedTransaction;
use solana_transaction_status::TransactionStatusMeta;

fn handle(
    tx: &VersionedTransaction,
    meta: &TransactionStatusMeta,
) -> anyhow::Result<()> {
    let parsed = parse_core(tx, meta)?;

    println!("success: {}", parsed.success);
    println!("instructions: {}", parsed.instructions.len());
    println!("events: {}", parsed.events.len());

    Ok(())
}
```

Important:

- `parse_core` does not perform any RPC calls
- `parse_core` is synchronous
- `parse_core` leaves `signature`, `slot`, and `block_time` at placeholder values because those are transport-layer concerns

### 2. Parse by signature using RPC

```rust
use parser_core::parse_transaction;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let parsed = parse_transaction(
        "48rLBRzdmWMY5UPrK3yUfnyAW526Ck1e384eijSwX6ARjNXod1ZwZmPbvzFjHT4CmS2xLFEQ1VyeyAT4TD4Rj2Dw"
    ).await?;

    println!("signature: {}", parsed.signature);
    println!("slot: {}", parsed.slot);
    println!("events: {:#?}", parsed.events);

    Ok(())
}
```

By default, this uses:

```text
https://api.mainnet-beta.solana.com
```

You can override it with:

```bash
export RPC_URL=https://your-rpc.example.com
```

Or call:

```rust
use parser_core::parse_transaction_with_rpc;

let parsed = parse_transaction_with_rpc(
    "48rLBRzdmWMY5UPrK3yUfnyAW526Ck1e384eijSwX6ARjNXod1ZwZmPbvzFjHT4CmS2xLFEQ1VyeyAT4TD4Rj2Dw",
    "https://your-rpc.example.com",
).await?;
```

### 3. Run the included example

The repository includes [`parser-core/examples/parse_core.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/examples/parse_core.rs), which fetches a transaction and prints the parsed event list.

```bash
export RPC_URL=https://your-rpc.example.com
cargo run -p parser-core --example parse_core -- 48rLBRzdmWMY5UPrK3yUfnyAW526Ck1e384eijSwX6ARjNXod1ZwZmPbvzFjHT4CmS2xLFEQ1VyeyAT4TD4Rj2Dw
```

## Example Output

This is a shortened example of the shape you get back:

```json
{
  "signature": "48rLBRzdmWMY5UPrK3yUfnyAW526Ck1e384eijSwX6ARjNXod1ZwZmPbvzFjHT4CmS2xLFEQ1VyeyAT4TD4Rj2Dw",
  "slot": 123456789,
  "success": true,
  "transaction_metadata": {
    "confirmation_status": "finalized",
    "confirmations": "max",
    "recent_blockhash": "9abc...",
    "fee_lamports": 5000,
    "fee_sol": "0.000005",
    "compute_units_consumed": 26758,
    "reserved_compute_units": 350000,
    "transaction_version": 0
  },
  "balance_changes": [
    {
      "account": "FromPubkey...",
      "raw_amount": "-2039280"
    },
    {
      "account": "DestinationTokenAccount...",
      "mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
      "raw_amount": "+5000000",
      "decimals": 6,
      "ui_amount": "+5"
    }
  ],
  "events": [
    {
      "event_type": "NativeTransfer",
      "program": "11111111111111111111111111111111",
      "accounts": ["FromPubkey...", "ToPubkey..."],
      "asset_type": "SOL",
      "decimals": 9,
      "data": {
        "from": "FromPubkey...",
        "to": "ToPubkey...",
        "lamports": "2039280",
        "decimals": 9
      }
    },
    {
      "event_type": "TokenTransfer",
      "program": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
      "accounts": [
        "SourceTokenAccount...",
        "DestinationTokenAccount...",
        "AuthorityPubkey..."
      ],
      "asset_type": "TOKEN",
      "mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
      "decimals": 6,
      "data": {
        "source": "SourceTokenAccount...",
        "destination": "DestinationTokenAccount...",
        "authority": "AuthorityPubkey...",
        "amount": "5000000",
        "decimals": null
      }
    }
  ]
}
```

Notice the token event:

- the event itself has `mint` and `decimals`
- the inner `data` payload may still contain `decimals: null` for plain `Transfer`

That is expected with the current enrichment strategy.

## API Server

The optional API server lives in [`api-server/src/main.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/api-server/src/main.rs).

Start it with:

```bash
export RPC_URL=https://your-rpc.example.com
cargo run -p api-server
```

It listens on:

```text
http://0.0.0.0:3000
```

### Request

```bash
curl -X POST http://localhost:3000/parse-tx \
  -H 'content-type: application/json' \
  -d '{"signature":"48rLBRzdmWMY5UPrK3yUfnyAW526Ck1e384eijSwX6ARjNXod1ZwZmPbvzFjHT4CmS2xLFEQ1VyeyAT4TD4Rj2Dw"}'
```

### Response behavior

The handler is implemented in [`api-server/src/handlers/parse_handler.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/api-server/src/handlers/parse_handler.rs).

Status codes:

- `200 OK` for successful parsing
- `400 Bad Request` for invalid signatures
- `404 Not Found` when the transaction is missing
- `502 Bad Gateway` for RPC failures
- `422 Unprocessable Entity` when the RPC response cannot be decoded into native parser inputs

## Extending The Parser

Program-specific decoding is based on the `Decoder` trait in [`parser-core/src/decoders/registry.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/decoders/registry.rs).

You can implement a decoder for a custom program:

```rust
use parser_core::decoders::Decoder;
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
        let _ = (instruction, accounts);
        None
    }

    fn decode_event(
        &self,
        instruction: &CompiledInstruction,
        accounts: &[String],
    ) -> Option<ParsedEvent> {
        let _ = (instruction, accounts);
        None
    }
}
```

### Important extension detail

`parse_core` currently uses the default built-in registry internally.

So if you want to use custom decoders today, you need to use the lower-level parser pipeline yourself:

```rust
use parser_core::decoders::DecoderRegistry;
use parser_core::parser::{
    build_instruction_tree, compute_balance_changes, parse_instructions, resolve_accounts
};

let accounts = resolve_accounts(&tx, &meta)?;
let balance_changes = compute_balance_changes(&meta, &accounts)?;
let tree = build_instruction_tree(&tx, &meta)?;

let mut registry = DecoderRegistry::new();
registry.register(Box::new(JupiterDecoder));

let (instructions, events) =
    parse_instructions(&tree, &accounts, &registry, &balance_changes)?;
```

That gives you a clean way to extend decoding without modifying the built-in decoders, but there is not yet a `parse_core_with_registry` convenience API.

## Error Handling

Errors are defined in [`parser-core/src/error.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/error.rs).

The library distinguishes between:

- invalid signatures
- transaction not found
- RPC failures
- decode/translation failures while converting RPC responses into parser inputs

## Tests

There are:

- unit tests in decoder and parser modules
- an integration test in [`parser-core/tests/integration.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/tests/integration.rs)

The integration test fetches a real mainnet transaction and verifies that:

- parsing succeeds
- instructions exist
- balance changes exist
- semantic events are emitted
- token events end up enriched with mint and decimals

Run local unit tests with:

```bash
cargo test -p parser-core --lib
```

Run the full parser-core test suite, including the networked integration test, with:

```bash
cargo test -p parser-core
```

## Limitations And Current Behavior

This README is intentionally aligned with the code as it exists today.

- Semantic events are only emitted for System `Transfer` and SPL Token `Transfer` / `TransferChecked` / `MintTo` / `MintToChecked` / `Burn` / `BurnChecked`.
- SPL Token 2022 is recognized by name in fallback paths but does not have its own decoder yet.
- Unknown programs and unknown instruction variants are preserved, but only as `Unknown` plus raw base64 instruction data.
- Token enrichment depends on transaction balance metadata. If a mint cannot be inferred from token balance changes, the event may still lack `mint` and `decimals`.
- `parse_core` returns placeholder values for `signature`, `slot`, and `block_time`.
- The instruction output attaches recorded inner instructions under the outer instruction, but does not currently rebuild a deeper stack-aware CPI tree.
- Reserved compute units are derived from top-level Compute Budget instructions only.

## When To Use Which Entry Point

Use `parse_core` when:

- you already have native Solana transaction structs
- you are parsing inside a stream processor
- you want to avoid RPC and async overhead

Use `parse_transaction` when:

- you have only a signature
- you want the library to fetch and decode the transaction for you

Use `api-server` when:

- you want to expose parsing over HTTP
- you are integrating from another service or language

## Development Notes

Relevant implementation files:

- [`parser-core/src/lib.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/lib.rs)
- [`parser-core/src/parser/account_resolver.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/parser/account_resolver.rs)
- [`parser-core/src/parser/balance_diff.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/parser/balance_diff.rs)
- [`parser-core/src/parser/instruction_tree.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/parser/instruction_tree.rs)
- [`parser-core/src/parser/instruction_parser.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/parser/instruction_parser.rs)
- [`parser-core/src/decoders/registry.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/decoders/registry.rs)
- [`parser-core/src/decoders/system_program.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/decoders/system_program.rs)
- [`parser-core/src/decoders/token_program.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/parser-core/src/decoders/token_program.rs)
- [`api-server/src/handlers/parse_handler.rs`](/Users/shouvikmohanta/Developer/projects/tx-parser/api-server/src/handlers/parse_handler.rs)

If you are extending the parser, those are the best places to start reading.
