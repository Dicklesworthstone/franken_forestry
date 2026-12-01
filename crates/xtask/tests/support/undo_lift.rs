//! Rebuild a lift's origin from its committed target and registered patch (shared by the lift e2e tests).

use xtask::lifts;

/// Undo a header-first lift: drop the target's four header lines and put back, at its origin line, every line the
/// patch removes. Callers keep the pinned blob id in their fixture, so a wrong rebuild fails their clean step.
pub fn undo_lift(target: &[u8], patch: &[u8]) -> Vec<u8> {
    let p = lifts::parse_patch(patch).expect("the registered patch parses");
    let mut lines: Vec<Vec<u8>> = target
        .split_inclusive(|&b| b == b'\n')
        .skip(4)
        .map(<[u8]>::to_vec)
        .collect();
    for h in &p.hunks {
        let mut at = if h.old_len == 0 {
            h.old_start
        } else {
            h.old_start - 1
        };
        for (tag, text) in &h.lines {
            match tag {
                b'-' => {
                    lines.insert(at, text.clone());
                    at += 1;
                }
                b' ' => at += 1,
                _ => {}
            }
        }
    }
    lines.concat()
}
