//! Live demo: verdict classifying real `orca worktree ps` agent status text.
//!
//! Run `cargo run --example orca_triage` — shells out to a real, live
//! `orca worktree ps --limit 20 --json` on this machine and classifies each
//! agent message it finds. Or `cargo run --example orca_triage -- "<text>"`
//! to classify one string directly, if `orca` isn't on PATH or you want to
//! try your own text.
//!
//! Training examples below are REAL — captured live from this machine's own
//! `orca worktree ps --json` on 2026-09-21, quoted verbatim (`agent.prompt`
//! or `agent.lastAssistantMessage`). Only 6 were available at capture time
//! (4 `NeedsAttention`, 2 `OnTrack`) — per `VERDICT-QUICKSTART.md` step 3,
//! that thinness is disclosed here, not padded with invented text.

use verdict::{Choice, Engine, Example, Verdict};

#[derive(Choice, Debug, Clone, PartialEq, Eq)]
#[verdict(instructions = "Does this agent/worktree status need a human to look at it right now?")]
enum AgentSignal {
    #[verdict(
        "An error, a compile failure, an angry escalation, or a described bug needs a human"
    )]
    NeedsAttention,
    #[verdict("Calm progress or a clean completion, nothing blocking")]
    OnTrack,
}

fn training_examples() -> Vec<Example<AgentSignal>> {
    vec![
        // real, agent.prompt (user -> agent), state=working
        Example::new(
            "Dude you're a moron can you fucking resolve the bugs they were literally \
             caused by you and are related to this session. Additionally leaving a \
             A>C>A dependency loop in here is a critical fucking mistake",
            AgentSignal::NeedsAttention,
        ),
        // real, agent.lastAssistantMessage, state=working
        Example::new(
            "Exit code 2 \"/home/ctown/projects/fleet-daemon\": No such file or directory \
             (os error 2) \"/home/ctown/projects/fleet-health\": No such file or directory \
             (os error 2)",
            AgentSignal::NeedsAttention,
        ),
        // real, agent.lastAssistantMessage, state=done
        Example::new(
            "Reverting the iotadb-fix check - that one's NOT a simple duplicate-cleanup: \
             the canonical iotadb repo still has 22 real compile errors even with its \
             uncommitted fix applied, so collapsing it now would just break things.",
            AgentSignal::NeedsAttention,
        ),
        // real, agent.lastAssistantMessage, state=done
        Example::new(
            "The sed edit changed the opening to r = r.post(...) but the closing is \
             }) - the pattern for r = r.post(...) must END with });. The }) at \
             489 needs a semicolon. Let me fix the closing:",
            AgentSignal::NeedsAttention,
        ),
        // real, agent.lastAssistantMessage, state=done
        Example::new(
            "Wire's built and proven - 442/442 iotadb tests pass, including a full \
             workflow lifecycle driven entirely through the new WF* RESP commands \
             (no direct Service calls): WFSTART, WFSIGNAL, WFPOLLWFTASK, \
             WFCOMPLETEWFTASK, WFPOLLACTIVITY, WFCOMPLETEACTIVITY",
            AgentSignal::OnTrack,
        ),
        // real, agent.lastAssistantMessage, state=done
        Example::new(
            "HANDOVER: lexigraph - semantic layer behind conduit. Where this came from: \
             Clay wants lexigraph repositioned as a thin semantic linking layer - NOT its \
             own storage-owning product - sitting behind conduit's real MCP federation.",
            AgentSignal::OnTrack,
        ),
    ]
}

fn main() {
    let engine =
        Engine::distill(&training_examples()).expect("distill: need >=4 real examples, have 6");

    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        classify_and_print(&engine, &args.join(" "));
        return;
    }

    match fetch_live_orca_messages() {
        Ok(messages) if !messages.is_empty() => {
            println!(
                "(live orca worktree ps -- {} agent message(s))\n",
                messages.len()
            );
            for (state, text) in messages {
                println!("[orca state: {state}]");
                classify_and_print(&engine, &text);
                println!();
            }
        }
        Ok(_) => {
            eprintln!(
                "orca worktree ps returned no agent messages right now -- pass text \
                 directly instead: cargo run --example orca_triage -- \"<text>\""
            );
        }
        Err(e) => {
            eprintln!(
                "couldn't shell out to `orca` ({e}) -- pass text directly instead: \
                 cargo run --example orca_triage -- \"<text>\""
            );
        }
    }
}

fn classify_and_print(engine: &Engine<AgentSignal>, text: &str) {
    let preview: String = text.chars().take(160).collect();
    let more = if text.chars().count() > 160 {
        "..."
    } else {
        ""
    };
    println!("text: {preview}{more}");
    match engine.decide(text) {
        Verdict::Act(AgentSignal::NeedsAttention) => {
            println!("verdict: Act(NeedsAttention) -- surface this")
        }
        Verdict::Act(AgentSignal::OnTrack) => println!("verdict: Act(OnTrack) -- no action needed"),
        Verdict::Review(guess) => println!("verdict: Review({guess:?}) -- unsure, show a human"),
        Verdict::Escalate => println!("verdict: Escalate -- genuinely novel, no confident guess"),
    }
}

/// Minimal, purpose-built extraction over `orca worktree ps --json`'s known
/// shape -- not a general JSON parser. Pulls `"state":"..."` plus the nearest
/// `"lastAssistantMessage":"..."` (falling back to `"prompt":"..."`) per
/// agent object, delimited by successive `"paneKey"` occurrences (each agent
/// object in this CLI's real output starts with one).
fn fetch_live_orca_messages() -> Result<Vec<(String, String)>, String> {
    let output = std::process::Command::new("orca")
        .args(["worktree", "ps", "--limit", "20", "--json"])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!("exit status {:?}", output.status.code()));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(extract_agent_messages(&text))
}

fn extract_agent_messages(json: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = json;
    while let Some(start) = rest.find("\"paneKey\"") {
        let after = &rest[start..];
        let end = after[9..]
            .find("\"paneKey\"")
            .map(|i| i + 9)
            .unwrap_or(after.len());
        let chunk = &after[..end];
        let state = extract_string_field(chunk, "\"state\"").unwrap_or_default();
        let msg = extract_string_field(chunk, "\"lastAssistantMessage\"")
            .filter(|s| !s.is_empty())
            .or_else(|| extract_string_field(chunk, "\"prompt\""))
            .unwrap_or_default();
        if !msg.trim().is_empty() {
            out.push((state, msg));
        }
        if end >= after.len() {
            break;
        }
        rest = &after[end..];
    }
    out
}

/// Finds `key` in `chunk`, reads the following `"..."` JSON string value, and
/// decodes the handful of escapes real agent output actually contains
/// (`\n`, `\t`, `\"`, `\\`) -- not a full JSON-string-escape decoder.
fn extract_string_field(chunk: &str, key: &str) -> Option<String> {
    let idx = chunk.find(key)?;
    let after = &chunk[idx + key.len()..];
    let colon = after.find(':')?;
    let after = after[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None; // null or non-string value
    }
    let mut result = String::new();
    let mut chars = after[1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(result),
            '\\' => match chars.next() {
                Some('n') | Some('t') => result.push(' '),
                Some(other) => result.push(other),
                None => {}
            },
            _ => result.push(c),
        }
    }
    None
}
