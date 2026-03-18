//! Instruction tree: preserve outer and inner instructions (CPI).
//! meta.inner_instructions[i].index is the outer instruction index; attach inner instructions there.

use solana_sdk::instruction::CompiledInstruction;
use solana_sdk::transaction::VersionedTransaction;
use solana_transaction_status::TransactionStatusMeta;

use crate::error::ParserError;

/// Node in the instruction tree: one compiled instruction and its inner (CPI) children.
pub struct InstructionTreeNode {
    pub instruction: CompiledInstruction,
    pub inner: Vec<InstructionTreeNode>,
}

/// Build the instruction tree from top-level message instructions and meta.inner_instructions.
///
/// Each top-level instruction may have a list of inner instructions (CPIs) recorded in meta.
/// This function groups them by outer instruction index to reconstruct the call tree.
pub fn build_instruction_tree(
    tx: &VersionedTransaction,
    meta: &TransactionStatusMeta,
) -> Result<Vec<InstructionTreeNode>, ParserError> {
    let top_level = tx.message.instructions();
    let inner_groups = meta.inner_instructions.as_deref().unwrap_or(&[]);

    let inner_by_index: std::collections::HashMap<
        u8,
        Vec<&solana_transaction_status::InnerInstruction>,
    > = inner_groups
        .iter()
        .flat_map(|g| g.instructions.iter().map(move |ii| (g.index, ii)))
        .fold(std::collections::HashMap::new(), |mut m, (idx, ii)| {
            m.entry(idx).or_default().push(ii);
            m
        });

    let mut out = Vec::with_capacity(top_level.len());
    for (i, ix) in top_level.iter().enumerate() {
        let inner_ixs = inner_by_index
            .get(&(i as u8))
            .map(|v| {
                v.iter()
                    .map(|ii| InstructionTreeNode {
                        instruction: ii.instruction.clone(),
                        inner: vec![],
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.push(InstructionTreeNode {
            instruction: ix.clone(),
            inner: inner_ixs,
        });
    }
    Ok(out)
}
