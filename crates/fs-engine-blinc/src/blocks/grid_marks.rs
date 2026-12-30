//! The sort marks of a grid head: the two short texts that follow the label of a column the rows are ordered by. They are text objects of
//! the grid node (`sort-mark-ascending`, `sort-mark-descending`); without them the engine shows a thin `^` (ascending) and `v` (descending).
//!
//! Pattern: Value reader – the two texts of one node, with the plain characters as the fallback.

use fs_core_engine::Node;

use super::read::text_of;

/// The default mark of an ascending order: a thin pointing up, as a plain text character.
const ASCENDING: &str = "^";
/// The default mark of a descending order: a thin pointing down, as a plain text character.
const DESCENDING: &str = "v";

/// The two marks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortMarks {
    /// The mark of a column ordered ascending.
    pub ascending: String,
    /// The mark of a column ordered descending.
    pub descending: String,
}

impl Default for SortMarks {
    fn default() -> Self {
        Self {
            ascending: ASCENDING.to_owned(),
            descending: DESCENDING.to_owned(),
        }
    }
}

impl SortMarks {
    /// The marks the grid node carries as text; a missing or empty one is the default character.
    pub fn of(node: &Node) -> Self {
        let pick = |slot: &str, fallback: &str| {
            text_of(node, slot)
                .filter(|text| !text.is_empty())
                .unwrap_or_else(|| fallback.to_owned())
        };
        Self {
            ascending: pick("sort-mark-ascending", ASCENDING),
            descending: pick("sort-mark-descending", DESCENDING),
        }
    }

    /// The mark of an order word of a column node (`ascending` or `descending`); none for any other.
    pub fn mark(&self, order: &str) -> Option<&str> {
        match order {
            "ascending" => Some(&self.ascending),
            "descending" => Some(&self.descending),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_marks_are_thin_text_characters() {
        let marks = SortMarks::default();
        assert_eq!(marks.mark("ascending"), Some("^"));
        assert_eq!(marks.mark("descending"), Some("v"));
        assert_eq!(marks.mark("sideways"), None);
    }
}
