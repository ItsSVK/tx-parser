//! Balance difference engine: compute SOL and token balance changes from
//! meta.pre_balances, meta.post_balances, meta.pre_token_balances, meta.post_token_balances.
//!
//! Token amounts are computed using raw integer strings (the `amount` field) to
//! avoid floating-point precision loss. No f64 arithmetic is used.

use solana_transaction_status::TransactionStatusMeta;

use crate::error::ParserError;
use crate::models::BalanceChange;

/// Compute SOL (lamports) and SPL token balance changes for all accounts.
/// Token diffs use integer arithmetic on raw amounts; no floating-point math.
pub fn compute_balance_changes(
    meta: &TransactionStatusMeta,
    accounts: &[String],
) -> Result<Vec<BalanceChange>, ParserError> {
    let mut changes = Vec::new();

    // SOL balance changes (in lamports).
    for (i, &post) in meta.post_balances.iter().enumerate() {
        let pre = meta.pre_balances.get(i).copied().unwrap_or(0);
        let diff = post as i64 - pre as i64;
        if diff != 0 {
            let account = accounts.get(i).cloned().unwrap_or_else(|| i.to_string());
            changes.push(BalanceChange {
                account,
                mint: None,
                raw_amount: format_signed(diff),
                decimals: None,
                ui_amount: None,
            });
        }
    }

    // Token balance changes — integer arithmetic only.
    let pre_tokens = meta.pre_token_balances.as_deref().unwrap_or(&[]);
    let post_tokens = meta.post_token_balances.as_deref().unwrap_or(&[]);

    // Index pre-token balances by (account_index, mint).
    let mut pre_map: std::collections::HashMap<(u8, String), (u64, u8)> = pre_tokens
        .iter()
        .map(|t| {
            let raw: u64 = t.ui_token_amount.amount.parse().unwrap_or(0);
            ((t.account_index, t.mint.clone()), (raw, t.ui_token_amount.decimals))
        })
        .collect();

    for t in post_tokens {
        let key = (t.account_index, t.mint.clone());
        let post_raw: u64 = t.ui_token_amount.amount.parse().unwrap_or(0);
        let decimals = t.ui_token_amount.decimals;
        let (pre_raw, _) = pre_map.remove(&key).unwrap_or((0, decimals));

        let diff = token_diff(pre_raw, post_raw);
        if diff != 0 {
            let account = accounts
                .get(t.account_index as usize)
                .cloned()
                .unwrap_or_else(|| t.account_index.to_string());
            changes.push(BalanceChange {
                account,
                mint: Some(t.mint.clone()),
                raw_amount: format_signed(diff),
                decimals: Some(decimals),
                ui_amount: Some(format_token_ui_amount(diff, decimals)),
            });
        }
    }

    // Accounts that had a pre-balance but no post-balance (token account closed or zeroed).
    for ((account_index, mint), (pre_raw, decimals)) in pre_map {
        if pre_raw != 0 {
            let diff = token_diff(pre_raw, 0);
            let account = accounts
                .get(account_index as usize)
                .cloned()
                .unwrap_or_else(|| account_index.to_string());
            changes.push(BalanceChange {
                account,
                mint: Some(mint),
                raw_amount: format_signed(diff),
                decimals: Some(decimals),
                ui_amount: Some(format_token_ui_amount(diff, decimals)),
            });
        }
    }

    Ok(changes)
}

/// Compute the signed diff between two raw token amounts.
fn token_diff(pre: u64, post: u64) -> i64 {
    if post >= pre {
        (post - pre) as i64
    } else {
        -((pre - post) as i64)
    }
}

/// Format a signed integer as "+N" or "-N".
fn format_signed(n: i64) -> String {
    if n >= 0 {
        format!("+{}", n)
    } else {
        n.to_string()
    }
}

/// Convert a signed raw token amount to a human-readable decimal string.
/// Uses integer arithmetic only — no f64 involved.
fn format_token_ui_amount(diff: i64, decimals: u8) -> String {
    let abs_val = diff.unsigned_abs();
    let sign = if diff >= 0 { "+" } else { "-" };

    if decimals == 0 {
        return format!("{}{}", sign, abs_val);
    }

    let divisor = 10u64.pow(decimals as u32);
    let whole = abs_val / divisor;
    let frac = abs_val % divisor;

    if frac == 0 {
        format!("{}{}", sign, whole)
    } else {
        let frac_str = format!("{:0>width$}", frac, width = decimals as usize);
        let trimmed = frac_str.trim_end_matches('0');
        format!("{}{}.{}", sign, whole, trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::{format_signed, format_token_ui_amount, token_diff};

    #[test]
    fn sol_diff_positive() {
        assert_eq!(format_signed(500), "+500");
    }

    #[test]
    fn sol_diff_negative() {
        assert_eq!(format_signed(-500), "-500");
    }

    #[test]
    fn token_diff_increase() {
        assert_eq!(token_diff(1_000_000, 1_500_000), 500_000);
    }

    #[test]
    fn token_diff_decrease() {
        assert_eq!(token_diff(1_500_000, 1_000_000), -500_000);
    }

    #[test]
    fn ui_amount_formats_without_float() {
        assert_eq!(format_token_ui_amount(1_500_000, 6), "+1.5");
        assert_eq!(format_token_ui_amount(-1_000_001, 6), "-1.000001");
        assert_eq!(format_token_ui_amount(1_000_000, 6), "+1");
        assert_eq!(format_token_ui_amount(500, 0), "+500");
    }
}
