//! Line-aware truncation. Splits at `\n` boundaries so callers don't see
//! half a line of JSON or a partial stack-trace frame.

/// Keep up to `max_lines` lines by taking half from the start and half
/// from the end, replacing the middle with an elision marker. The marker
/// reports the number of omitted lines and the number of omitted chars.
///
/// Returns the input unchanged if it already fits.
pub fn truncate_middle_lines(s: &str, max_lines: usize) -> String {
    let lines: Vec<&str> = s.split('\n').collect();
    let total = lines.len();
    if total <= max_lines {
        return s.to_string();
    }
    let head = max_lines / 2;
    let tail = max_lines - head;
    let omitted_lines = total - head - tail;

    let head_part = lines[..head].join("\n");
    let tail_part = lines[total - tail..].join("\n");
    let omitted_chars: usize = lines[head..total - tail]
        .iter()
        .map(|l| l.len() + 1) // +1 for the newline
        .sum::<usize>()
        .saturating_sub(1); // last omitted line doesn't have a trailing newline that survived

    let marker = format!("\n[{omitted_lines} lines / {omitted_chars} chars truncated]\n");
    let mut out = String::with_capacity(head_part.len() + marker.len() + tail_part.len());
    out.push_str(&head_part);
    out.push_str(&marker);
    out.push_str(&tail_part);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines_of(n: usize) -> String {
        (0..n).map(|i| format!("line {i}\n")).collect::<String>()
    }

    #[test]
    fn passthrough_when_under_cap() {
        let s = "a\nb\nc";
        assert_eq!(truncate_middle_lines(s, 100), s);
    }

    #[test]
    fn passthrough_when_at_cap() {
        let s = lines_of(10);
        // split('\n') on "...\n" yields 11 entries (last empty), so cap=11 passes
        assert_eq!(truncate_middle_lines(&s, 11), s);
    }

    #[test]
    fn keeps_head_and_tail_lines() {
        let s = lines_of(100);
        let out = truncate_middle_lines(&s, 4);
        assert!(out.starts_with("line 0\nline 1"));
        assert!(out.contains("line 99"));
        assert!(out.contains("lines /"));
        assert!(out.contains("truncated"));
    }

    #[test]
    fn marker_reports_omitted_line_count() {
        let s = lines_of(20); // -> 21 entries
        let out = truncate_middle_lines(&s, 4); // head=2 tail=2 -> 17 omitted
        assert!(out.contains("17 lines"));
    }

    #[test]
    fn marker_reports_exact_omitted_char_count() {
        // 5 lines, no trailing newline. With max=2 -> head=1, tail=1, so
        // the removed slice between "AAA\n" and "\nE" is "BBBB\nCC\nDDDDD"
        // which is exactly 13 chars.
        let s = "AAA\nBBBB\nCC\nDDDDD\nE";
        let out = truncate_middle_lines(s, 2);
        assert!(out.starts_with("AAA\n"));
        assert!(out.ends_with("\nE"));
        assert!(out.contains("3 lines / 13 chars truncated"));
    }

    #[test]
    fn odd_max_splits_one_more_to_tail() {
        let s = lines_of(20);
        let out = truncate_middle_lines(&s, 5); // head=2 tail=3
        assert!(out.starts_with("line 0\nline 1\n"));
        // tail keeps the last 3 entries (indices 18,19,empty)
        assert!(out.ends_with("line 18\nline 19\n"));
    }
}
