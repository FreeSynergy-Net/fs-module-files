//! Safe file names. A title (a window title, a person's text) is untrusted: it never becomes a path as it is.
//!
//! Pattern: Value Object – nearest fit; deviation: pure functions that build and check names, no own type.

/// Longest slug taken from a title.
pub const MAX_SLUG_LEN: usize = 40;
/// Longest name this module builds or accepts.
const MAX_NAME_LEN: usize = 120;

const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Turns any text into a short, portable name part: ASCII letters and digits are kept (lower-cased), everything else becomes `_`, runs of
/// `_` collapse, the edges are trimmed, the length is limited, an empty result is `untitled`, a reserved Windows device name gets a trailing
/// `_`. The result never contains `.`, `/`, `\`, `:` or any of `<>"|?*`.
#[must_use]
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    let mut last_separator = true;
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            last_separator = false;
        } else if !last_separator {
            out.push('_');
            last_separator = true;
        }
        if out.len() >= MAX_SLUG_LEN {
            break;
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        return "untitled".to_owned();
    }
    let mut s = trimmed.to_owned();
    if RESERVED.iter().any(|r| r.eq_ignore_ascii_case(&s)) {
        s.push('_');
    }
    s
}

/// The whole-second stamp for a file name from an RFC 3339 instant in UTC (`2026-11-23T10:15:00.000Z` gives `20261123T101500Z`); `None` for
/// text that is not such an instant.
#[must_use]
pub fn compact_stamp(rfc3339: &str) -> Option<String> {
    let whole = rfc3339.get(..19)?;
    let bytes = whole.as_bytes();
    let shape_ok = bytes.iter().enumerate().all(|(i, b)| match i {
        4 | 7 => *b == b'-',
        10 => *b == b'T',
        13 | 16 => *b == b':',
        _ => b.is_ascii_digit(),
    });
    let utc = rfc3339.get(19..).is_some_and(|rest| {
        let rest = rest.strip_suffix('Z').unwrap_or("\u{0}");
        rest.is_empty()
            || rest
                .strip_prefix('.')
                .is_some_and(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()))
    });
    (shape_ok && utc).then(|| format!("{}Z", whole.replace(['-', ':'], "")))
}

/// `<program>_<stamp>_<random>_<slug of the title>.<extension>`, for example `capture_20261123T101500Z_k3f9a2_notepad_notes.png`. The
/// program, the random part and the extension are the caller's and must be plain (letters, digits); the title is slugged. `None` when a
/// plain part is not plain or the name would be too long.
#[must_use]
pub fn file_name(
    program: &str,
    stamp: &str,
    random: &str,
    title: &str,
    extension: &str,
) -> Option<String> {
    let plain = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric());
    let stamp_ok = stamp.len() == 16
        && stamp.ends_with('Z')
        && stamp.bytes().all(|b| b.is_ascii_alphanumeric());
    if !(plain(program) && stamp_ok && plain(random) && plain(extension)) {
        return None;
    }
    let name = format!("{program}_{stamp}_{random}_{}.{extension}", slug(title));
    (name.len() <= MAX_NAME_LEN).then_some(name)
}

/// Is this a name this module could have built or that is safe as ONE plain component: not empty, at most 120 bytes, no leading dot, only
/// ASCII letters, digits, `_`, `-` and a single dot before the extension, never `..`?
#[must_use]
pub fn is_safe_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name);
    !RESERVED.iter().any(|r| r.eq_ignore_ascii_case(stem))
        && !name.ends_with('.')
        && !name.is_empty()
        && name.len() <= MAX_NAME_LEN
        && !name.starts_with('.')
        && name.bytes().filter(|b| *b == b'.').count() <= 1
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_becomes_a_portable_name_part() {
        assert_eq!(slug("Notepad – notes.txt"), "notepad_notes_txt");
        assert_eq!(slug("../../etc/passwd"), "etc_passwd");
        assert_eq!(slug("   "), "untitled");
        assert_eq!(slug("CON"), "con_");
        assert!(slug(&"a".repeat(500)).len() <= MAX_SLUG_LEN);
        assert!(!slug("a:b*c?d").contains([':', '*', '?', '.', '/']));
    }

    #[test]
    fn the_stamp_is_the_whole_second_in_utc_only() {
        assert_eq!(
            compact_stamp("2026-11-23T10:15:00.000Z").as_deref(),
            Some("20261123T101500Z")
        );
        assert_eq!(
            compact_stamp("2026-11-23T10:15:00Z").as_deref(),
            Some("20261123T101500Z")
        );
        assert_eq!(compact_stamp("2026-11-23T10:15:00+01:00"), None);
        assert_eq!(compact_stamp("2026-11-23T10:15:00.000+01:00Z"), None);
        assert_eq!(compact_stamp("2026-11-23T10:15:00.Z"), None);
        assert_eq!(compact_stamp("2026-11-23T10:15:00xZ"), None);
        assert_eq!(compact_stamp("not a time at all"), None);
        assert_eq!(compact_stamp(""), None);
    }

    #[test]
    fn a_name_has_the_program_the_stamp_the_random_part_and_the_slug() {
        let n = file_name(
            "capture",
            "20261123T101500Z",
            "k3f9a2",
            "Notepad: notes",
            "png",
        )
        .expect("name");
        assert_eq!(n, "capture_20261123T101500Z_k3f9a2_notepad_notes.png");
        assert!(is_safe_name(&n));
    }

    #[test]
    fn a_plain_part_that_is_not_plain_gives_no_name() {
        assert_eq!(
            file_name("cap/ture", "20261123T101500Z", "k3", "t", "png"),
            None
        );
        assert_eq!(file_name("capture", "2026", "k3", "t", "png"), None);
        assert_eq!(
            file_name("capture", "20261123T101500Z", "", "t", "png"),
            None
        );
        assert_eq!(
            file_name("capture", "20261123T101500Z", "k3", "t", "p.ng"),
            None
        );
    }

    #[test]
    fn the_safe_name_check_refuses_paths_and_oddities() {
        for bad in [
            "",
            ".hidden",
            "a/b",
            "a\\b",
            "..",
            "a..b",
            "a.b.c",
            "a b",
            "a\0b",
            "é.png",
            &"a".repeat(121),
        ] {
            assert!(!is_safe_name(bad), "{bad:?}");
        }
        for bad in ["CON.png", "nul.txt", "Com1", "a."] {
            assert!(!is_safe_name(bad), "{bad:?}");
        }
        assert!(is_safe_name("0001_x.png"));
        assert!(is_safe_name("a-b_c"));
    }
}
