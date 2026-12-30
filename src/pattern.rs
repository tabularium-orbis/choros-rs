//! Zero-dependency, zero-allocation regular-expression matcher for bounded
//! ASCII digit/character-class patterns used by `travel`, `phone`, and `address`.
//!
//! Supported grammar (validated at generation time by `choros-gen`):
//! - Literals (ASCII bytes) and escaped literals (e.g. `\-`)
//! - `\d` (ASCII digit `0..=9`), both standalone and inside `[...]`
//! - Character classes `[...]` with literal bytes, `\d`, `\-`, and `a-b` ranges
//! - Non-capturing groups `(?:...)` and capturing groups `(...)` (up to 9)
//! - Alternation `|`
//! - Quantifiers `?`, `{m}`, `{m,n}` (greedy, leftmost-first)
//! - Anchors `^`, `$`, and ASCII word boundary `\b`

/// Captured submatch byte offsets from a pattern match.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Captures {
    /// End byte offset of the overall match in the input.
    pub end: usize,
    /// Start/end byte offsets for capturing groups `$1`..`$9` (0-indexed).
    pub groups: [Option<(usize, usize)>; 9],
}

impl Captures {
    /// Returns whether any capturing group matched.
    pub(crate) fn has_any_group(&self) -> bool {
        self.groups.iter().any(Option::is_some)
    }

    /// Expands `$1`..`$9` and `${1}`..`${9}` references in `template` using `input`.
    pub(crate) fn expand(&self, template: &str, input: &str) -> String {
        let bytes = template.as_bytes();
        let mut out = String::with_capacity(template.len() + input.len());
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'$' && i + 1 < bytes.len() {
                if bytes[i + 1] == b'{'
                    && i + 3 < bytes.len()
                    && bytes[i + 2].is_ascii_digit()
                    && bytes[i + 2] != b'0'
                    && bytes[i + 3] == b'}'
                {
                    let idx = (bytes[i + 2] - b'1') as usize;
                    if let Some((s, e)) = self.groups[idx] {
                        out.push_str(&input[s..e]);
                    }
                    i += 4;
                    continue;
                }
                if bytes[i + 1].is_ascii_digit() && bytes[i + 1] != b'0' {
                    let idx = (bytes[i + 1] - b'1') as usize;
                    if let Some((s, e)) = self.groups[idx] {
                        out.push_str(&input[s..e]);
                    }
                    i += 2;
                    continue;
                }
            }
            // Safe because templates are ASCII or valid UTF-8; copy single char when non-ASCII.
            let ch = template[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
        out
    }
}

/// Reports whether `pattern` matches the entire `input` (`^(?:pattern)$`).
pub(crate) fn match_full(pattern: &str, input: &str) -> bool {
    let mut caps = Captures::default();
    match_alts(
        pattern.as_bytes(),
        0,
        pattern.len(),
        &[],
        input.as_bytes(),
        0,
        true,
        &mut caps,
    )
}

/// Reports whether `pattern` matches a prefix of `input` (`^(?:pattern)`).
pub(crate) fn match_prefix(pattern: &str, input: &str) -> bool {
    let mut caps = Captures::default();
    match_alts(
        pattern.as_bytes(),
        0,
        pattern.len(),
        &[],
        input.as_bytes(),
        0,
        false,
        &mut caps,
    )
}

/// Matches `pattern` against the entire `input` and returns its capturing groups.
pub(crate) fn find_full(pattern: &str, input: &str) -> Option<Captures> {
    let mut caps = Captures::default();
    if match_alts(
        pattern.as_bytes(),
        0,
        pattern.len(),
        &[],
        input.as_bytes(),
        0,
        true,
        &mut caps,
    ) {
        Some(caps)
    } else {
        None
    }
}

/// Matches `pattern` as a prefix of `input` and returns its match end and capturing groups.
pub(crate) fn find_prefix(pattern: &str, input: &str) -> Option<Captures> {
    let mut caps = Captures::default();
    if match_alts(
        pattern.as_bytes(),
        0,
        pattern.len(),
        &[],
        input.as_bytes(),
        0,
        false,
        &mut caps,
    ) {
        Some(caps)
    } else {
        None
    }
}

#[derive(Clone, Copy)]
enum Step {
    Seq(usize, usize),
    EndCapture(usize, usize),
    GroupRepeat {
        inner_start: usize,
        close: usize,
        cap_group: Option<usize>,
        rem_min: usize,
        rem_max: usize,
    },
}

fn find_matching_paren(pat: &[u8], open_paren: usize, end: usize) -> usize {
    let mut depth = 0usize;
    let mut i = open_paren;
    while i < end {
        match pat[i] {
            b'\\' => i += 2,
            b'[' => {
                i += 1;
                while i < end && pat[i] != b']' {
                    i += 1;
                }
                i += 1;
            }
            b'(' => {
                depth += 1;
                i += 1;
            }
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    end
}

fn capture_index(pat: &[u8], open_paren: usize) -> usize {
    let mut idx = 0usize;
    let mut i = 0usize;
    while i < open_paren {
        match pat[i] {
            b'\\' => i += 2,
            b'[' => {
                i += 1;
                while i < open_paren && pat[i] != b']' {
                    i += 1;
                }
                i += 1;
            }
            b'(' => {
                if !(i + 2 < pat.len() && pat[i + 1] == b'?' && pat[i + 2] == b':') {
                    idx += 1;
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    idx
}

fn parse_quantifier(pat: &[u8], pos: usize, end: usize) -> (usize, usize, usize) {
    if pos >= end {
        return (1, 1, pos);
    }
    match pat[pos] {
        b'?' => (0, 1, pos + 1),
        b'{' => {
            let mut i = pos + 1;
            let mut min_v = 0usize;
            while i < end && pat[i].is_ascii_digit() {
                min_v = min_v * 10 + (pat[i] - b'0') as usize;
                i += 1;
            }
            let max_v = if i < end && pat[i] == b',' {
                i += 1;
                let mut m = 0usize;
                while i < end && pat[i].is_ascii_digit() {
                    m = m * 10 + (pat[i] - b'0') as usize;
                    i += 1;
                }
                m
            } else {
                min_v
            };
            if i < end && pat[i] == b'}' {
                i += 1;
            }
            (min_v, max_v, i)
        }
        _ => (1, 1, pos),
    }
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn byte_matches_atom(pat: &[u8], atom_start: usize, atom_end: usize, ch: u8) -> bool {
    if pat[atom_start] == b'\\' && atom_start + 1 < atom_end {
        return match pat[atom_start + 1] {
            b'd' => ch.is_ascii_digit(),
            other => ch == other,
        };
    }
    if pat[atom_start] == b'[' {
        let mut j = atom_start + 1;
        while j < atom_end && pat[j] != b']' {
            if pat[j] == b'\\' && j + 1 < atom_end && pat[j + 1] != b']' {
                if pat[j + 1] == b'd' {
                    if ch.is_ascii_digit() {
                        return true;
                    }
                    j += 2;
                    continue;
                }
                let item = pat[j + 1];
                if j + 3 < atom_end && pat[j + 2] == b'-' && pat[j + 3] != b']' {
                    let hi = if pat[j + 3] == b'\\' && j + 4 < atom_end && pat[j + 4] != b']' {
                        let v = pat[j + 4];
                        j += 5;
                        v
                    } else {
                        let v = pat[j + 3];
                        j += 4;
                        v
                    };
                    if ch >= item && ch <= hi {
                        return true;
                    }
                } else {
                    if ch == item {
                        return true;
                    }
                    j += 2;
                }
                continue;
            }
            let item = pat[j];
            if j + 2 < atom_end && pat[j + 1] == b'-' && pat[j + 2] != b']' {
                let hi = if pat[j + 2] == b'\\' && j + 3 < atom_end && pat[j + 3] != b']' {
                    let v = pat[j + 3];
                    j += 4;
                    v
                } else {
                    let v = pat[j + 2];
                    j += 3;
                    v
                };
                if ch >= item && ch <= hi {
                    return true;
                }
            } else {
                if ch == item {
                    return true;
                }
                j += 1;
            }
        }
        return false;
    }
    ch == pat[atom_start]
}

#[allow(clippy::too_many_arguments)]
fn match_alts(
    pat: &[u8],
    start: usize,
    end: usize,
    cont: &[Step],
    input: &[u8],
    pos: usize,
    full: bool,
    caps: &mut Captures,
) -> bool {
    let mut alt_start = start;
    let mut depth = 0usize;
    let mut i = start;
    while i <= end {
        if i == end || (pat[i] == b'|' && depth == 0) {
            if match_chain(pat, alt_start, i, cont, input, pos, full, caps) {
                return true;
            }
            alt_start = i + 1;
            i += 1;
            continue;
        }
        match pat[i] {
            b'\\' => i += 2,
            b'[' => {
                i += 1;
                while i < end && pat[i] != b']' {
                    i += 1;
                }
                i += 1;
            }
            b'(' => {
                depth += 1;
                i += 1;
            }
            b')' => {
                depth -= 1;
                i += 1;
            }
            _ => i += 1,
        }
    }
    false
}

fn push_steps(prefix: &[Step], rest: &[Step], buf: &mut [Step; 32]) -> usize {
    let mut len = 0usize;
    for &step in prefix {
        if len < buf.len() {
            buf[len] = step;
            len += 1;
        }
    }
    let copy = rest.len().min(buf.len() - len);
    buf[len..len + copy].copy_from_slice(&rest[..copy]);
    len + copy
}

fn run_cont(
    pat: &[u8],
    cont: &[Step],
    input: &[u8],
    pos: usize,
    full: bool,
    caps: &mut Captures,
) -> bool {
    let Some((&first, rest)) = cont.split_first() else {
        if full && pos != input.len() {
            return false;
        }
        caps.end = pos;
        return true;
    };
    match first {
        Step::Seq(s, e) => match_chain(pat, s, e, rest, input, pos, full, caps),
        Step::EndCapture(group_idx, start_pos) => {
            let old = caps.groups[group_idx];
            caps.groups[group_idx] = Some((start_pos, pos));
            if run_cont(pat, rest, input, pos, full, caps) {
                true
            } else {
                caps.groups[group_idx] = old;
                false
            }
        }
        Step::GroupRepeat {
            inner_start,
            close,
            cap_group,
            rem_min,
            rem_max,
        } => match_group_repeat(
            pat,
            inner_start,
            close,
            cap_group,
            rem_min,
            rem_max,
            rest,
            input,
            pos,
            full,
            caps,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn match_group_repeat(
    pat: &[u8],
    inner_start: usize,
    close: usize,
    cap_group: Option<usize>,
    rem_min: usize,
    rem_max: usize,
    cont: &[Step],
    input: &[u8],
    pos: usize,
    full: bool,
    caps: &mut Captures,
) -> bool {
    if rem_max > 0 {
        let mut buf = [Step::Seq(0, 0); 32];
        let mut prefix = [Step::Seq(0, 0); 2];
        let mut plen = 0usize;
        if let Some(g) = cap_group {
            prefix[plen] = Step::EndCapture(g, pos);
            plen += 1;
        }
        if rem_max > 1 {
            prefix[plen] = Step::GroupRepeat {
                inner_start,
                close,
                cap_group,
                rem_min: rem_min.saturating_sub(1),
                rem_max: rem_max - 1,
            };
            plen += 1;
        }
        let len = push_steps(&prefix[..plen], cont, &mut buf);
        if match_alts(pat, inner_start, close, &buf[..len], input, pos, full, caps) {
            return true;
        }
    }
    if rem_min == 0 {
        return run_cont(pat, cont, input, pos, full, caps);
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn match_chain(
    pat: &[u8],
    start: usize,
    end: usize,
    cont: &[Step],
    input: &[u8],
    pos: usize,
    full: bool,
    caps: &mut Captures,
) -> bool {
    if start >= end {
        return run_cont(pat, cont, input, pos, full, caps);
    }

    if pat[start] == b'^' {
        if pos != 0 {
            return false;
        }
        return match_chain(pat, start + 1, end, cont, input, pos, full, caps);
    }

    if pat[start] == b'$' {
        if pos != input.len() {
            return false;
        }
        return match_chain(pat, start + 1, end, cont, input, pos, full, caps);
    }

    if pat[start] == b'\\' && start + 1 < end && pat[start + 1] == b'b' {
        let left = pos > 0 && is_word_byte(input[pos - 1]);
        let right = pos < input.len() && is_word_byte(input[pos]);
        if left == right {
            return false;
        }
        return match_chain(pat, start + 2, end, cont, input, pos, full, caps);
    }

    if pat[start] == b'(' {
        let close = find_matching_paren(pat, start, end);
        let is_non_capturing =
            start + 2 < close && pat[start + 1] == b'?' && pat[start + 2] == b':';
        let inner_start = if is_non_capturing {
            start + 3
        } else {
            start + 1
        };
        let cap_group = if is_non_capturing {
            None
        } else {
            let idx = capture_index(pat, start);
            if idx < 9 { Some(idx) } else { None }
        };
        let (min_rep, max_rep, next) = parse_quantifier(pat, close + 1, end);
        let mut buf = [Step::Seq(0, 0); 32];
        let len = if next < end {
            push_steps(&[Step::Seq(next, end)], cont, &mut buf)
        } else {
            push_steps(&[], cont, &mut buf)
        };
        return match_group_repeat(
            pat,
            inner_start,
            close,
            cap_group,
            min_rep,
            max_rep,
            &buf[..len],
            input,
            pos,
            full,
            caps,
        );
    }

    let atom_end = if pat[start] == b'\\' && start + 1 < end {
        start + 2
    } else if pat[start] == b'[' {
        let mut j = start + 1;
        while j < end && pat[j] != b']' {
            if pat[j] == b'\\' && j + 1 < end {
                j += 2;
            } else {
                j += 1;
            }
        }
        (j + 1).min(end)
    } else {
        start + 1
    };

    let (min_rep, max_rep, next) = parse_quantifier(pat, atom_end, end);
    let mut matched = 0usize;
    while matched < max_rep && pos + matched < input.len() {
        if byte_matches_atom(pat, start, atom_end, input[pos + matched]) {
            matched += 1;
        } else {
            break;
        }
    }
    if matched < min_rep {
        return false;
    }
    for k in (min_rep..=matched).rev() {
        if match_chain(pat, next, end, cont, input, pos + k, full, caps) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantifiers_captures_and_anchors() {
        assert!(match_full(r"(?:1|6\d)\d{7}|[135-9]\d{5}", "312345"));
        assert!(match_full(r"(?:1|6\d)\d{7}|[135-9]\d{5}", "612345678"));
        assert!(!match_full(r"(?:1|6\d)\d{7}|[135-9]\d{5}", "212345"));

        let caps = find_full(r"(\d{2})(\d{5})(\d{4})", "11961234567").unwrap();
        assert_eq!(caps.expand("($1) $2-$3", "11961234567"), "(11) 96123-4567");

        // Argentina national prefix rule with optional mobile 15 capture.
        let ar_pat = r"0?(?:(11)15)?";
        let m1 = find_prefix(ar_pat, "0111523456789").unwrap();
        assert_eq!(m1.end, 5);
        assert!(m1.has_any_group());
        assert_eq!(m1.expand("9$1", "0111523456789"), "911");

        let m2 = find_prefix(ar_pat, "01123456789").unwrap();
        assert_eq!(m2.end, 1);
        assert!(!m2.has_any_group());

        // End anchor inside alternation (AG rule).
        let ag = find_prefix(r"([457]\d{6})$|1", "4641234").unwrap();
        assert_eq!(ag.end, 7);
        assert_eq!(ag.expand("268$1", "4641234"), "2684641234");
        let ag2 = find_prefix(r"([457]\d{6})$|1", "12684641234").unwrap();
        assert_eq!(ag2.end, 1);
        assert!(!ag2.has_any_group());

        // Postal constructs: \d inside [...], word boundaries \b, and escaped dash \-.
        assert!(match_full(r"SW\d[\dA-Z]? ?\d[A-Z]{2}", "SW1A 1AA"));
        assert!(match_full(r"SW\d[\dA-Z]? ?\d[A-Z]{2}", "SW19 5AE"));
        assert!(match_prefix(
            r"(?:^|\b)(?:1[0-2]|[1-9])\d{2}(?:$|\b)",
            "1000"
        ));
        assert!(!match_prefix(
            r"(?:^|\b)(?:1[0-2]|[1-9])\d{2}(?:$|\b)",
            "10000"
        ));
        assert!(match_full(r"(96799)(?:[ \-](\d{4}))?", "96799-1234"));
        assert!(match_full(r"(96799)(?:[ \-](\d{4}))?", "96799 1234"));
    }
}
