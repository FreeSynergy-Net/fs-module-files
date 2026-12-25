//! Numbered names for `OnConflict::KeepBoth`.
//!
//! Pattern: Strategy (one small function) – `Notizen.md` becomes `Notizen (2).md`, then `Notizen (3).md`.

/// The first name of the form `stem (n).ext` (n from 2) that `taken` does not claim.
pub fn numbered(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => name.split_at(i),
        _ => (name, ""),
    };
    (2_u32..=u32::MAX)
        .map(|n| format!("{stem} ({n}){ext}"))
        .find(|candidate| !taken(candidate))
        .unwrap_or_else(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::numbered;

    #[test]
    fn numbers_before_the_extension() {
        assert_eq!(numbered("Notizen.md", |_| false), "Notizen (2).md");
        assert_eq!(
            numbered("Notizen.md", |n| n == "Notizen (2).md"),
            "Notizen (3).md"
        );
        assert_eq!(numbered("Makefile", |_| false), "Makefile (2)");
        assert_eq!(numbered(".bashrc", |_| false), ".bashrc (2)");
    }
}
