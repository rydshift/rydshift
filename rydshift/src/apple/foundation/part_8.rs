// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AttributedStringUnicodeScalarView {
    /// `Foundation.AttributedString.UnicodeScalarView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AttributedStringUnicodeScalarView {
        platform.never()
    }

    /// `Foundation.AttributedString.UnicodeScalarView.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> AttributedStringIndex {
        match self.absent {}
    }

    /// `Foundation.AttributedString.UnicodeScalarView.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> AttributedStringIndex {
        match self.absent {}
    }

    /// `Foundation.AttributedString.UnicodeScalarView.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.AttributedString.UnicodeScalarView.index(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(before:)"))]
    pub fn index_before(&self, i: &AttributedStringIndex) -> AttributedStringIndex {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.AttributedString.UnicodeScalarView.index(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(after:)"))]
    pub fn index_after(&self, i: &AttributedStringIndex) -> AttributedStringIndex {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.AttributedString.UnicodeScalarView.index(_:offsetBy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(_:offsetBy:)"))]
    pub fn index_offset_by(
        &self,
        i: &AttributedStringIndex,
        distance: isize,
    ) -> AttributedStringIndex {
        let _ = (i, distance);
        match self.absent {}
    }

    /// `Foundation.AttributedString.UnicodeScalarView.index(_:offsetBy:limitedBy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "index(_:offsetBy:limitedBy:)")
    )]
    pub fn index_offset_by_limited_by(
        &self,
        i: &AttributedStringIndex,
        distance: isize,
        limit: &AttributedStringIndex,
    ) -> Option<AttributedStringIndex> {
        let _ = (i, distance, limit);
        match self.absent {}
    }

    /// `Foundation.AttributedString.UnicodeScalarView.distance(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "distance(from:to:)"))]
    pub fn distance(&self, start: &AttributedStringIndex, end: &AttributedStringIndex) -> isize {
        let _ = (start, end);
        match self.absent {}
    }
}

/// `Foundation.AttributedSubstring`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedSubstring")
)]
pub struct AttributedSubstring {
    pub(crate) absent: Absent,
}

impl Clone for AttributedSubstring {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributedSubstring {
    /// `Foundation.AttributedSubstring.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AttributedSubstring {
        platform.never()
    }

    /// `Foundation.AttributedSubstring.base`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "base"))]
    pub fn base(&self) -> AttributedString {
        match self.absent {}
    }

    /// `Foundation.AttributedSubstring.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.AttributedSubstring.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> AttributedStringIndex {
        match self.absent {}
    }

    /// `Foundation.AttributedSubstring.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> AttributedStringIndex {
        match self.absent {}
    }

    /// `Foundation.AttributedSubstring.setAttributes(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAttributes(_:)"))]
    pub fn set_attributes(&mut self, attributes: &AttributeContainer) {
        let _ = attributes;
        match self.absent {}
    }

    /// `Foundation.AttributedSubstring.mergeAttributes(_:mergePolicy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mergeAttributes(_:mergePolicy:)")
    )]
    pub fn merge_attributes(
        &mut self,
        attributes: &AttributeContainer,
        merge_policy: AttributedStringAttributeMergePolicy,
    ) {
        let _ = (attributes, merge_policy);
        match self.absent {}
    }

    /// `Foundation.AttributedSubstring.replaceAttributes(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceAttributes(_:with:)"))]
    pub fn replace_attributes(
        &mut self,
        attributes: &AttributeContainer,
        others: &AttributeContainer,
    ) {
        let _ = (attributes, others);
        match self.absent {}
    }

    /// `Foundation.AttributedSubstring.runs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "runs"))]
    pub fn runs(&self) -> AttributedStringRuns {
        match self.absent {}
    }

    /// `Foundation.AttributedSubstring.characters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characters"))]
    pub fn characters(&self) -> AttributedStringCharacterView {
        match self.absent {}
    }
}

impl AttributedSubstring {
    /// `Foundation.AttributedSubstring.unicodeScalars`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unicodeScalars"))]
    pub fn unicode_scalars(&self) -> AttributedStringUnicodeScalarView {
        match self.absent {}
    }

    /// `Foundation.AttributedSubstring.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.BlockOperation`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.BlockOperation"))]
pub struct BlockOperation {
    pub(crate) absent: Absent,
}

impl Clone for BlockOperation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl BlockOperation {
    /// The value as a `Foundation.Operation`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_operation(&self) -> Operation {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.BlockOperation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<BlockOperation> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &BlockOperation) -> bool {
        let _ = other;
        match self.absent {}
    }
}
