//! End-to-end shape checks of the public API.

use tool_output_truncate::{truncate_head, truncate_middle, truncate_middle_lines, truncate_tail};

#[test]
fn realistic_log_truncation() {
    let log: String = (0..5000)
        .map(|i| format!("2026-05-16T18:00:{i:05}Z INFO event id={i}\n"))
        .collect();
    let out = truncate_middle(&log, 1000);
    // budget for retained content is 1000, marker adds ~30 chars
    assert!(out.chars().count() <= 1100);
    // first event preserved
    assert!(out.starts_with("2026-05-16T18:00:00000Z"));
    // last event preserved (id=4999)
    assert!(out.contains("id=4999"));
    // elision marker present
    assert!(out.contains("truncated"));
}

#[test]
fn json_blob_head_only() {
    let json = format!("{{\"items\":[{}]}}", "1,".repeat(10_000));
    let out = truncate_head(&json, 200);
    assert!(out.starts_with("{\"items\":[1,1,1"));
    assert!(out.contains("truncated"));
}

#[test]
fn line_aware_keeps_full_lines() {
    let lines = (0..1000)
        .map(|i| format!("entry {i}\n"))
        .collect::<String>();
    let out = truncate_middle_lines(&lines, 10);
    // each retained line must be a complete one — no half lines
    for line in out.split('\n') {
        if line.is_empty() || line.contains("truncated") {
            continue;
        }
        // every non-marker line should match "entry N"
        assert!(line.starts_with("entry "), "got partial line: {line:?}");
    }
}

#[test]
fn tail_only_strategy() {
    let s = "preamble..............................................data we care about";
    let out = truncate_tail(s, 20);
    assert!(out.ends_with("data we care about"));
    assert!(!out.contains("preamble"));
}

#[test]
fn unicode_safety_under_aggressive_truncation() {
    // 100 emoji = 100 chars / 400 bytes
    let s = "\u{1f600}".repeat(100);
    let out = truncate_middle(&s, 10);
    assert!(out.chars().count() < 100);
    // must be valid UTF-8 (Rust enforces, but make the test explicit)
    assert!(std::str::from_utf8(out.as_bytes()).is_ok());
}

#[test]
fn no_marker_when_under_cap() {
    let small = "tiny output";
    assert!(!truncate_head(small, 1000).contains("truncated"));
    assert!(!truncate_tail(small, 1000).contains("truncated"));
    assert!(!truncate_middle(small, 1000).contains("truncated"));
    assert!(!truncate_middle_lines(small, 1000).contains("truncated"));
}
