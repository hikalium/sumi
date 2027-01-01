//! Terms whose repository-wide scope is advertised by the existing rule listing.
//! Callers scan the UTF-8 bytes of these terms, including code, quotes and non-UTF-8 files.
//! Encoded spellings such as UTF-16 or escaped JSON are not decoded by literal byte matching.

pub const FORBIDDEN_TERMS: &[&str] = &["正本"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_terms_are_nonempty_and_unique() {
        assert!(!FORBIDDEN_TERMS.is_empty());
        let mut seen = std::collections::HashSet::new();
        for term in FORBIDDEN_TERMS {
            assert!(!term.is_empty());
            assert!(seen.insert(term));
        }
    }
}
