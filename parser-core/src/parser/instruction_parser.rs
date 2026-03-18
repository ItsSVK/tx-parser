//! Instruction parsing: resolve program and accounts, run decoder registry, collect events.
//! Preserves the full instruction tree (outer + inner CPI nodes).

use crate::decoders::DecoderRegistry;
use crate::error::ParserError;
use crate::models::{ParsedEvent, ParsedInstruction};
use crate::parser::instruction_tree::InstructionTreeNode;

/// Parse a slice of instruction tree nodes into structured instructions and events.
///
/// Returns `(instructions, events)` where events are collected from all nodes
/// (outer and inner) by calling each decoder's `decode_event` method.
pub fn parse_instructions(
    nodes: &[InstructionTreeNode],
    accounts: &[String],
    registry: &DecoderRegistry,
) -> Result<(Vec<ParsedInstruction>, Vec<ParsedEvent>), ParserError> {
    let mut instructions = Vec::with_capacity(nodes.len());
    let mut events = Vec::new();

    for node in nodes {
        let (ix, mut node_events) = parse_node(node, accounts, registry)?;
        events.append(&mut node_events);
        instructions.push(ix);
    }

    Ok((instructions, events))
}

fn parse_node(
    node: &InstructionTreeNode,
    accounts: &[String],
    registry: &DecoderRegistry,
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
    if let Some(event) = registry.decode_event(&program_id, &node.instruction, accounts) {
        events.push(event);
    }

    // Recurse into inner (CPI) instructions, collecting their events too.
    let (inner_ixs, mut inner_events) = parse_instructions(&node.inner, accounts, registry)?;
    events.append(&mut inner_events);

    parsed.inner = inner_ixs;
    Ok((parsed, events))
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
