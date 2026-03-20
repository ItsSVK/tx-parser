use parser_core::{parse_core, rpc::fetch_transaction};

const RPC_URL: &str = "https://api.mainnet-beta.solana.com";

// Use a known transaction that includes token + SOL transfers
const TEST_SIGNATURE: &str =
    "48rLBRzdmWMY5UPrK3yUfnyAW526Ck1e384eijSwX6ARjNXod1ZwZmPbvzFjHT4CmS2xLFEQ1VyeyAT4TD4Rj2Dw";

#[tokio::test]
async fn parses_real_transaction_and_extracts_events() {
    // Fetch transaction
    let fetched = fetch_transaction(TEST_SIGNATURE, RPC_URL)
        .await
        .expect("failed to fetch transaction");

    // Parse using core
    let parsed = parse_core(fetched.transaction(), fetched.meta())
        .expect("failed to parse transaction");

    // Basic sanity checks
    assert!(parsed.success, "transaction should succeed");
    assert!(!parsed.instructions.is_empty(), "should have instructions");
    assert!(!parsed.balance_changes.is_empty(), "should have balance changes");

    // 🔥 Core value: events
    assert!(
        !parsed.events.is_empty(),
        "should extract semantic events"
    );

    // Ensure at least one transfer exists
    let has_transfer = parsed.events.iter().any(|e| {
        e.event_type == "TokenTransfer" || e.event_type == "NativeTransfer"
    });

    assert!(has_transfer, "should contain at least one transfer event");

    // Validate token events have mint + decimals
    for event in &parsed.events {
        if event.asset_type.as_deref() == Some("TOKEN") {
            assert!(
                event.mint.is_some(),
                "token event must have mint after enrichment"
            );

            assert!(
                event.decimals.is_some(),
                "token event must have decimals"
            );
        }
    }
}