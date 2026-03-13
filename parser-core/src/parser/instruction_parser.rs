//! Instruction parsing: resolve program and accounts, run decoder registry, preserve inner tree.

use crate::decoders::DecoderRegistry;
use crate::models::ParsedInstruction;
use crate::parser::instruction_tree::InstructionTreeNode;
use crate::error::ParserError;

pub fn parse_instructions(
    nodes: &[InstructionTreeNode],
    accounts: &[String],
    registry: &DecoderRegistry,
) -> Result<Vec<ParsedInstruction>, ParserError> {
    let mut out = Vec::with_capacity(nodes.len());
    for node in nodes {
        out.push(parse_node(node, accounts, registry)?);
    }
    Ok(out)
}

fn parse_node(
    node: &InstructionTreeNode,
    accounts: &[String],
    registry: &DecoderRegistry,
) -> Result<ParsedInstruction, ParserError> {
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

    let parsed = registry
        .decode(&program_id, &node.instruction, accounts)
        .unwrap_or_else(|| ParsedInstruction {
            program: program_id.clone(),
            accounts: account_refs,
            instruction_type: "Unknown".to_string(),
            data: Some(base64::Engine::encode(
                &base64::engine::general_purpose::STANDARD,
                &node.instruction.data,
            )),
            inner: vec![],
        });

    let inner = parse_instructions(&node.inner, accounts, registry)?;
    Ok(ParsedInstruction {
        inner,
        ..parsed
    })
}
