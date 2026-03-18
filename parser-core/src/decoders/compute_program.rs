//! Compute Budget Program (ComputeBudget111111111111111111111111111111) instruction decoder.
//! Controls compute unit limit, priority fee (compute unit price), heap frame, and loaded accounts size.
//! Instruction discriminator: first byte only.

use solana_sdk::instruction::CompiledInstruction;

use crate::models::ParsedInstruction;

const COMPUTE_BUDGET_PROGRAM_ID: &str = "ComputeBudget111111111111111111111111111111";

const REQUEST_HEAP_FRAME: u8 = 1;
const SET_COMPUTE_UNIT_LIMIT: u8 = 2;
const SET_COMPUTE_UNIT_PRICE: u8 = 3;
const SET_LOADED_ACCOUNTS_DATA_SIZE_LIMIT: u8 = 4;

fn instruction_type(data: &[u8]) -> &'static str {
    if data.is_empty() {
        return "Unknown";
    }
    match data[0] {
        REQUEST_HEAP_FRAME => "RequestHeapFrame",
        SET_COMPUTE_UNIT_LIMIT => "SetComputeUnitLimit",
        SET_COMPUTE_UNIT_PRICE => "SetComputeUnitPrice",
        SET_LOADED_ACCOUNTS_DATA_SIZE_LIMIT => "SetLoadedAccountsDataSizeLimit",
        _ => "Unknown",
    }
}

pub struct ComputeProgramDecoder;

impl super::Decoder for ComputeProgramDecoder {
    fn program_id(&self) -> &str {
        COMPUTE_BUDGET_PROGRAM_ID
    }

    fn decode_instruction(
        &self,
        instruction: &CompiledInstruction,
        accounts: &[String],
    ) -> Option<ParsedInstruction> {
        let account_refs: Vec<String> = instruction
            .accounts
            .iter()
            .filter_map(|&i| accounts.get(i as usize).cloned())
            .collect();
        Some(ParsedInstruction {
            program: COMPUTE_BUDGET_PROGRAM_ID.to_string(),
            program_name: Some("compute-budget".to_string()),
            accounts: account_refs,
            instruction_type: instruction_type(&instruction.data).to_string(),
            data: None,
            inner: vec![],
        })
    }
}
