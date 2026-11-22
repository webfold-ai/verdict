//! T0's real-crossing proof: spawns a REAL local MCP server (conduit's own
//! tested fixture, `conduit/src/bin/echo_mcp_fixture.rs`), federates it
//! through Conduit's real `spawn_upstreams`/`build_catalog`/`call_federated`
//! path, and produces one real `Observation` from the result -- then makes
//! one more call to a tool name guaranteed not to exist, producing a typed
//! `ActionReceipt` with `EffectStatus::Unsupported`.
//!
//! Run: `cargo build -p conduit --bin echo_mcp_fixture` first (builds the
//! fixture binary this demo shells out to), then
//! `cargo run -p verdict-companion --example observation_demo -- <path-to-echo_mcp_fixture-binary>`.

use conduit::federation::{
    build_catalog, call_federated, spawn_upstreams, McpConfig, McpLocalConfig,
};
// `apeiron::map::hashtrinity` is apeiron's own in-tree module, not the retired crate.
use apeiron::map::hashtrinity::Table;
use verdict_companion::contracts::{ActionReceipt, EffectStatus, Observation};

#[tokio::main]
async fn main() {
    let fixture_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/home/ctown/.cache/cargo-target/debug/echo_mcp_fixture".to_string());

    let mut servers = Table::new();
    servers.insert(
        "echo".to_string(),
        McpConfig::Local(McpLocalConfig {
            command: vec![fixture_path],
            cwd: None,
            environment: Table::new(),
            enabled: true,
            timeout: Some(30),
        }),
    );

    let (mut upstreams, skipped) = spawn_upstreams(&servers).await;
    for s in &skipped {
        eprintln!("skipped upstream: {s}");
    }
    if upstreams.is_empty() {
        eprintln!(
            "no upstreams spawned -- build the fixture first: \
             cargo build -p conduit --bin echo_mcp_fixture"
        );
        std::process::exit(1);
    }

    let catalog = build_catalog(&mut upstreams).await;
    println!("=== real MCP catalog crossing Conduit ===");
    println!("{} real tool(s) federated:", catalog.len());
    for entry in &catalog {
        println!("  {}", entry.prefixed_name);
    }
    println!();

    // ONE real local MCP observation crossing Conduit into the demo (T0 done-bar #2).
    if let Some(entry) = catalog.first() {
        let prefixed = entry.prefixed_name.clone();
        let raw = call_federated(
            &catalog,
            &mut upstreams,
            &prefixed,
            serde_json::json!({"text": "hello from T0"}),
        )
        .await
        .map(|r| r.map_err(|e| e.to_string()));
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let observation = Observation::from_mcp_call(
            "obs-demo-1",
            "session-demo",
            "tenant-demo",
            &prefixed,
            raw.as_ref().unwrap(),
            now,
        );
        println!("REAL Observation, crossed Conduit end-to-end:");
        println!("{}", serde_json::to_string_pretty(&observation).unwrap());
        println!();
    }

    // An unsupported action returns a typed result (T0 done-bar #3).
    let started = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let unsupported = call_federated(
        &catalog,
        &mut upstreams,
        "definitely_not_a_real_federated_tool",
        serde_json::json!({}),
    )
    .await
    .map(|r| r.map_err(|e| e.to_string()));
    let finished = started;
    let receipt = ActionReceipt::from_dispatch(
        "receipt-demo-unsupported",
        "action-demo-unsupported",
        &unsupported,
        started,
        finished,
    );
    assert_eq!(
        receipt.effect_status,
        EffectStatus::Unsupported,
        "a catalog miss must type as Unsupported, not Failed or a panic"
    );
    println!("typed unsupported-action ActionReceipt (no panic, no generic error string):");
    println!("{}", serde_json::to_string_pretty(&receipt).unwrap());
}
