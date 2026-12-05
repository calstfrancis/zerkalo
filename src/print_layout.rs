//! The paper a compiled document is laid out on.

/// Two page sizes count as the same paper if they agree to within this many points. Typst's
/// layout arithmetic leaves sub-point drift on pages that are nominally identical, so an exact
/// comparison reports uniform documents as mixed.
const SIZE_EPSILON_PT: f64 = 0.5;

/// The paper size a document is laid out on, taken from its first page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaperSpec {
    /// Width of the first page as laid out; landscape documents are wider than tall here.
    pub width_pt: f64,
    pub height_pt: f64,
    /// False when the document mixes page sizes, which Typst allows via a mid-document
    /// `#set page()`.
    pub uniform: bool,
}

impl PaperSpec {
    /// Derive the spec from every page's size, in layout order; `None` for a document with no
    /// pages.
    pub fn from_page_sizes(sizes: &[(f64, f64)]) -> Option<Self> {
        let (width_pt, height_pt) = *sizes.first()?;
        let uniform = sizes.iter().all(|(w, h)| {
            (w - width_pt).abs() <= SIZE_EPSILON_PT && (h - height_pt).abs() <= SIZE_EPSILON_PT
        });
        Some(PaperSpec {
            width_pt,
            height_pt,
            uniform,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_document_has_no_paper_spec() {
        assert_eq!(PaperSpec::from_page_sizes(&[]), None);
    }

    #[test]
    fn sub_point_drift_is_still_uniform_but_a_real_change_is_not() {
        let same = PaperSpec::from_page_sizes(&[(595.0, 842.0), (595.2, 841.9)]).unwrap();
        assert!(same.uniform);
        let mixed = PaperSpec::from_page_sizes(&[(595.0, 842.0), (842.0, 595.0)]).unwrap();
        assert!(!mixed.uniform);
    }
}
