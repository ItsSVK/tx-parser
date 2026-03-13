//! Balance difference engine: compute SOL and token balance changes from
//! meta.pre_balances, meta.post_balances, meta.pre_token_balances, meta.post_token_balances.

use crate::models::BalanceChange;
use crate::rpc::fetch_transaction::FetchedTransaction;

/// Compute SOL and token balance changes.
pub fn compute_balance_changes(
    fetched: &FetchedTransaction,
    accounts: &[String],
) -> Result<Vec<BalanceChange>, crate::error::ParserError> {
    let meta = fetched.meta();
    let mut changes = Vec::new();

    for (i, &post) in meta.post_balances.iter().enumerate() {
        let pre = meta.pre_balances.get(i).copied().unwrap_or(0);
        let diff = post as i64 - pre as i64;
        if diff != 0 {
            let account = accounts.get(i).cloned().unwrap_or_else(|| i.to_string());
            changes.push(BalanceChange {
                account,
                mint: None,
                change: format!("{}{}", if diff >= 0 { "+" } else { "" }, diff),
                decimals: None,
            });
        }
    }

    let pre_tokens = meta.pre_token_balances.as_deref().unwrap_or(&[]);
    let post_tokens = meta.post_token_balances.as_deref().unwrap_or(&[]);
    let mut pre_map: std::collections::HashMap<(u8, String), (f64, u8)> = pre_tokens
        .iter()
        .map(|t| {
            (
                (t.account_index, t.mint.clone()),
                (
                    t.ui_token_amount.ui_amount.unwrap_or(0.0),
                    t.ui_token_amount.decimals,
                ),
            )
        })
        .collect();
    for t in post_tokens {
        let key = (t.account_index, t.mint.clone());
        let post_val = t.ui_token_amount.ui_amount.unwrap_or(0.0);
        let decimals = t.ui_token_amount.decimals;
        let (pre_val, _) = pre_map.remove(&key).unwrap_or((0.0, decimals));
        let diff = post_val - pre_val;
        if diff != 0.0 {
            let account = accounts
                .get(t.account_index as usize)
                .cloned()
                .unwrap_or_else(|| t.account_index.to_string());
            let change_str = format!("{}{}", if diff >= 0.0 { "+" } else { "" }, diff);
            changes.push(BalanceChange {
                account,
                mint: Some(t.mint.clone()),
                change: change_str,
                decimals: Some(decimals),
            });
        }
    }
    for ((account_index, mint), (pre_val, decimals)) in pre_map {
        if pre_val != 0.0 {
            let account = accounts
                .get(account_index as usize)
                .cloned()
                .unwrap_or_else(|| account_index.to_string());
            changes.push(BalanceChange {
                account,
                mint: Some(mint),
                change: format!("-{}", pre_val),
                decimals: Some(decimals),
            });
        }
    }

    Ok(changes)
}
