//! Live demo: verdict classifying `orca worktree ps` agent status text.
//!
//! Run `cargo run --example orca_triage` — shells out to a live
//! `orca worktree ps --limit 20 --json` on this machine and classifies each
//! agent message it finds. Or `cargo run --example orca_triage -- "<text>"`
//! to classify one string directly, if `orca` isn't on PATH or you want to
//! try your own text.
//!
//! Text read from `orca worktree ps` stays on the machine it came from and is
//! never written to this repository. The six training lines below (4
//! `NeedsAttention`, 2 `OnTrack`) were written for this example in the shape of
//! agent status text; they are not quoted from any person, model or machine.
//! A real wiring uses real lines collected as `VERDICT-QUICKSTART.md` step 3
//! says; these only show the shape.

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
        // written for this example
        Example::new(
            "error[E0425]: cannot find value `config` in this scope. The build stops in \
             src/main.rs and the tests do not compile",
            AgentSignal::NeedsAttention,
        ),
        // written for this example
        Example::new(
            "Blocked: the migration stopped on a duplicate key error in the orders table \
             after the third fixture row; nothing was committed",
            AgentSignal::NeedsAttention,
        ),
        // written for this example
        Example::new(
            "The patch applies, but the linter still rejects two unused variables in the \
             same function and I have not found the cause",
            AgentSignal::NeedsAttention,
        ),
        // written for this example
        Example::new(
            "Escalating: both branches pin the same crate to different revisions and I \
             cannot tell which revision was tested",
            AgentSignal::NeedsAttention,
        ),
        // written for this example
        Example::new(
            "The change is complete: the README and the examples are updated, the public \
             API is unchanged, and it is ready for review",
            AgentSignal::OnTrack,
        ),
        // written for this example
        Example::new(
            "Finished the rename; the build is clean and the full test suite passes on \
             this machine. Nothing is left to do",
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
