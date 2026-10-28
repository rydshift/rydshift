// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl IndexSet {
    /// `Foundation.IndexSet.formSymmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formSymmetricDifference(_:)"))]
    pub fn form_symmetric_difference(&mut self, other: &IndexSet) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexSet.intersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(_:)"))]
    pub fn intersection(&self, other: &IndexSet) -> IndexSet {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexSet.formIntersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formIntersection(_:)"))]
    pub fn form_intersection(&mut self, other: &IndexSet) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexSet.update(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(with:)"))]
    pub fn update(&mut self, integer: isize) -> Option<isize> {
        let _ = integer;
        match self.absent {}
    }

    /// `Foundation.IndexSet.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(&mut self, integer: isize) -> Option<isize> {
        let _ = integer;
        match self.absent {}
    }

    /// `Foundation.IndexSet.removeAll()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAll()"))]
    pub fn remove_all(&mut self) {
        match self.absent {}
    }

    /// `Foundation.IndexSet.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.IndexSet.shift(startingAt:by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shift(startingAt:by:)"))]
    pub fn shift(&mut self, integer: isize, delta: isize) {
        let _ = (integer, delta);
        match self.absent {}
    }

    /// `Foundation.IndexSet.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.IndexSet.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

impl IndexSet {
    /// `Foundation.IndexSet.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.IndexSet.Index`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.IndexSet.Index")
)]
pub struct IndexSetIndex {
    pub(crate) absent: Absent,
}

impl Clone for IndexSetIndex {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl IndexSetIndex {
    /// `Foundation.IndexSet.Index.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.IndexSet.RangeView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.IndexSet.RangeView")
)]
pub struct IndexSetRangeView {
    pub(crate) absent: Absent,
}

impl Clone for IndexSetRangeView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl IndexSetRangeView {
    /// `Foundation.IndexSet.RangeView.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.IndexSet.RangeView.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.IndexSet.RangeView.index(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(after:)"))]
    pub fn index_after(&self, i: isize) -> isize {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.IndexSet.RangeView.index(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(before:)"))]
    pub fn index_before(&self, i: isize) -> isize {
        let _ = i;
        match self.absent {}
    }
}

/// `Foundation.InlinePresentationIntent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.InlinePresentationIntent", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InlinePresentationIntent(pub usize);

impl std::ops::BitOr for InlinePresentationIntent {
    type Output = InlinePresentationIntent;

    fn bitor(self, other: InlinePresentationIntent) -> InlinePresentationIntent {
        InlinePresentationIntent(self.0 | other.0)
    }
}

impl InlinePresentationIntent {
    /// `Foundation.InlinePresentationIntent.emphasized`.
    pub const EMPHASIZED: InlinePresentationIntent = InlinePresentationIntent(1);

    /// `Foundation.InlinePresentationIntent.stronglyEmphasized`.
    pub const STRONGLY_EMPHASIZED: InlinePresentationIntent = InlinePresentationIntent(2);

    /// `Foundation.InlinePresentationIntent.code`.
    pub const CODE: InlinePresentationIntent = InlinePresentationIntent(4);

    /// `Foundation.InlinePresentationIntent.strikethrough`.
    pub const STRIKETHROUGH: InlinePresentationIntent = InlinePresentationIntent(32);

    /// `Foundation.InlinePresentationIntent.softBreak`.
    pub const SOFT_BREAK: InlinePresentationIntent = InlinePresentationIntent(64);

    /// `Foundation.InlinePresentationIntent.lineBreak`.
    pub const LINE_BREAK: InlinePresentationIntent = InlinePresentationIntent(128);

    /// `Foundation.InlinePresentationIntent.inlineHTML`.
    pub const INLINE_HTML: InlinePresentationIntent = InlinePresentationIntent(256);

    /// `Foundation.InlinePresentationIntent.blockHTML`.
    pub const BLOCK_HTML: InlinePresentationIntent = InlinePresentationIntent(512);
}
