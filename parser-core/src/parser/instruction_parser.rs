//! Instruction parsing: resolve program and accounts, run decoder registry, collect events.
//! Preserves the full instruction tree (outer + inner CPI nodes).

use std::collections::HashMap;

use crate::decoders::DecoderRegistry;
use crate::error::ParserError;
use crate::models::{BalanceChange, ParsedEvent, ParsedInstruction};
use crate::parser::instruction_tree::InstructionTreeNode;

/// Parse a slice of instruction tree nodes into structured instructions and events.
///
/// `balance_changes` is used to build a per-account mint map so that token events
/// emitted by decoders that lack a mint (e.g. plain `Transfer`) can be enriched
/// with the correct mint address and decimal precision.
///
/// Returns `(instructions, events)` where events are collected from all nodes
/// (outer and inner) by calling each decoder's `decode_event` method.
pub fn parse_instructions(
    nodes: &[InstructionTreeNode],
    accounts: &[String],
    registry: &DecoderRegistry,
    balance_changes: &[BalanceChange],
) -> Result<(Vec<ParsedInstruction>, Vec<ParsedEvent>), ParserError> {
    // Build account → (mint, decimals) map once, shared across all nodes.
    // Only token balance changes carry a mint; SOL changes are skipped.
    let account_mint_map: HashMap<String, (String, u8)> = balance_changes
        .iter()
        .filter_map(|c| {
            let mint = c.mint.as_ref()?;
            let decimals = c.decimals?;
            Some((c.account.clone(), (mint.clone(), decimals)))
        })
        .collect();

    let mut instructions = Vec::with_capacity(nodes.len());
    let mut events = Vec::new();

    for node in nodes {
        let (ix, mut node_events) =
            parse_node(node, accounts, registry, balance_changes, &account_mint_map)?;
        events.append(&mut node_events);
        instructions.push(ix);
    }

    Ok((instructions, events))
}

fn parse_node(
    node: &InstructionTreeNode,
    accounts: &[String],
    registry: &DecoderRegistry,
    balance_changes: &[BalanceChange],
    account_mint_map: &HashMap<String, (String, u8)>,
) -> Result<(ParsedInstruction, Vec<ParsedEvent>), ParserError> {
    let program_id_index = node.instruction.program_id_index as usize;
    let program_id = accounts
        .get(program_id_index)
        .cloned()
        .unwrap_or_else(|| program_id_index.to_string());

    let account_refs: Vec<String> = node
        .instruction
        .accounts
        .iter()
        .filter_map(|&i| accounts.get(i as usize).cloned())
        .collect();

    // Attempt structured decode first; fall back to an Unknown entry with raw base64 data.
    let mut parsed = registry
        .decode_instruction(&program_id, &node.instruction, accounts)
        .unwrap_or_else(|| ParsedInstruction {
            program: program_id.clone(),
            program_name: known_program_name(&program_id).map(str::to_string),
            accounts: account_refs,
            instruction_type: "Unknown".to_string(),
            data: Some(base64::Engine::encode(
                &base64::engine::general_purpose::STANDARD,
                &node.instruction.data,
            )),
            inner: vec![],
        });

    // Collect event from this instruction, if the decoder emits one.
    let mut events = Vec::new();
    if let Some(mut event) = registry.decode_event(&program_id, &node.instruction, accounts) {
        // Enrich token events that lack a mint by looking up the source or destination
        // account in the balance-change map derived from transaction metadata.
        if event.asset_type.as_deref() == Some("TOKEN") && event.mint.is_none() {
            let resolved = match event.event_type.as_str() {
                // Transfer: source → fallback → destination
                "TokenTransfer" => event
                    .data
                    .get("source")
                    .and_then(|v| v.as_str())
                    .and_then(|s| account_mint_map.get(s))
                    .or_else(|| {
                        event
                            .data
                            .get("destination")
                            .and_then(|v| v.as_str())
                            .and_then(|d| account_mint_map.get(d))
                    }),
        
                // Mint: tokens are created → destination holds mint
                "TokenMint" => event
                    .data
                    .get("destination")
                    .and_then(|v| v.as_str())
                    .and_then(|d| account_mint_map.get(d)),
        
                // Burn: tokens removed → source holds mint
                "TokenBurn" => event
                    .data
                    .get("source")
                    .and_then(|v| v.as_str())
                    .and_then(|s| account_mint_map.get(s)),
        
                _ => None,
            };
        
            if let Some((mint, decimals)) = resolved {
                event.mint = Some(mint.clone());
                event.decimals = Some(*decimals);
        
                if let Some(obj) = event.data.as_object_mut() {
                    obj.remove("_enrichment");
                }
            }
        }

        events.push(event);
    }

    // Recurse into inner (CPI) instructions, collecting their events too.
    // Pass balance_changes and the already-built map down to avoid rebuilding.
    let (inner_ixs, mut inner_events) =
        parse_instructions_inner(&node.inner, accounts, registry, balance_changes, account_mint_map)?;
    events.append(&mut inner_events);

    parsed.inner = inner_ixs;
    Ok((parsed, events))
}

/// Internal recursive helper that reuses the already-built `account_mint_map`
/// instead of rebuilding it on every recursive call.
fn parse_instructions_inner(
    nodes: &[InstructionTreeNode],
    accounts: &[String],
    registry: &DecoderRegistry,
    balance_changes: &[BalanceChange],
    account_mint_map: &HashMap<String, (String, u8)>,
) -> Result<(Vec<ParsedInstruction>, Vec<ParsedEvent>), ParserError> {
    let mut instructions = Vec::with_capacity(nodes.len());
    let mut events = Vec::new();

    for node in nodes {
        let (ix, mut node_events) =
            parse_node(node, accounts, registry, balance_changes, account_mint_map)?;
        events.append(&mut node_events);
        instructions.push(ix);
    }

    Ok((instructions, events))
}

/// Map well-known program IDs to human-readable names.
fn known_program_name(program_id: &str) -> Option<&'static str> {
    match program_id {
        "11111111111111111111111111111111" => Some("system"),
        "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA" => Some("spl-token"),
        "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb" => Some("spl-token-2022"),
        "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL" => Some("spl-associated-token-account"),
        "ComputeBudget111111111111111111111111111111" => Some("compute-budget"),
        "Vote111111111111111111111111111111111111111h" => Some("vote"),
        "BPFLoaderUpgradeab1e11111111111111111111111" => Some("bpf-upgradeable-loader"),
        "Sysvar1111111111111111111111111111111111111" => Some("sysvar"),
        "SysvarRent111111111111111111111111111111111" => Some("sysvar-rent"),
        "SysvarC1ock11111111111111111111111111111111" => Some("sysvar-clock"),
        _ => None,
    }
}
