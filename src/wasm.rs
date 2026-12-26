use std::collections::BTreeMap;

use wasm_bindgen::prelude::*;

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

fn default_registry() -> BTreeMap<&'static str, u32> {
    let mut map = BTreeMap::new();
    map.insert("/usr/local/bin/cargo", 0o755);
    map.insert("/usr/local/bin/rustc", 0o755);
    map.insert("/usr/local/bin/python3", 0o755);
    map.insert("/usr/bin/python3", 0o755);
    map.insert("/usr/bin/git", 0o755);
    map.insert("/usr/bin/grep", 0o755);
    map.insert("/usr/bin/sh", 0o755);
    map.insert("/bin/sh", 0o755);
    map.insert("/bin/ls", 0o755);
    map.insert("/bin/cat", 0o755);
    map.insert("/usr/bin/readme.txt", 0o644); // non-executable sample
    map
}

/// Simulates `cli-which` PATH lookup and Unix execute-bit checks (`mode & 0o111 != 0`).
#[wasm_bindgen]
pub fn run_which(command: &str, path_env: &str, find_all: bool) -> String {
    let cmd = command.trim();
    if cmd.is_empty() {
        return "{\"found\":false,\"checked\":0,\"matches\":[],\"report\":\"cli-which: empty command\"}".to_string();
    }
    let reg = default_registry();
    let mut checked = Vec::new();
    let mut matches = Vec::new();

    if cmd.contains('/') {
        if let Some(&mode) = reg.get(cmd) {
            let exec = mode & 0o111 != 0;
            checked.push(format!("{cmd} (mode {mode:04o}, exec={exec})"));
            if exec {
                matches.push(cmd.to_string());
            }
        } else {
            checked.push(format!("{cmd} (not found)"));
        }
    } else {
        for dir in path_env.split(':') {
            let dir = dir.trim().trim_end_matches('/');
            if dir.is_empty() {
                continue;
            }
            let candidate = format!("{dir}/{cmd}");
            if let Some(&mode) = reg.get(candidate.as_str()) {
                let exec = mode & 0o111 != 0;
                checked.push(format!("{candidate} (mode {mode:04o}, exec={exec})"));
                if exec {
                    matches.push(candidate);
                    if !find_all {
                        break;
                    }
                }
            } else {
                checked.push(format!("{candidate} (miss)"));
            }
        }
    }

    let mut report = String::new();
    if matches.is_empty() {
        report.push_str(&format!("{cmd}: not found in PATH\n"));
    } else {
        for m in &matches {
            report.push_str(&format!("{m}\n"));
        }
    }
    report.push_str("\n--- virtual PATH probe trace ---\n");
    report.push_str(&checked.join("\n"));

    let found = !matches.is_empty();
    format!(
        "{{\"found\":{},\"checked\":{},\"count\":{},\"report\":\"{}\"}}",
        found,
        checked.len(),
        matches.len(),
        escape_json(&report)
    )
}
