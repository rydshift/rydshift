// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextRange {
    /// `UIKit.NSTextRange.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSTextRange.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, text_range: &NsTextRange) -> bool {
        let _ = text_range;
        match self.absent {}
    }

    /// `UIKit.NSTextRange.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, text_range: &NsTextRange) -> bool {
        let _ = text_range;
        match self.absent {}
    }

    /// `UIKit.NSTextRange.intersects(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersects(_:)"))]
    pub fn intersects(&self, text_range: &NsTextRange) -> bool {
        let _ = text_range;
        match self.absent {}
    }

    /// `UIKit.NSTextRange.intersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(_:)"))]
    pub fn intersection(&self, text_range: &NsTextRange) -> Option<NsTextRange> {
        let _ = text_range;
        match self.absent {}
    }

    /// `UIKit.NSTextRange.union(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:)"))]
    pub fn union_(&self, text_range: &NsTextRange) -> NsTextRange {
        let _ = text_range;
        match self.absent {}
    }
}

/// `UIKit.NSTextScalingType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.NSTextScalingType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextScalingType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "iOS"))]
    IOs,
}

/// `UIKit.NSTextSelection`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextSelection"))]
pub struct NsTextSelection {
    pub(crate) absent: Absent,
}

impl Clone for NsTextSelection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextSelection {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextSelection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextSelection) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextSelection {
    /// `UIKit.NSTextSelection.init(_:affinity:granularity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:affinity:granularity:)"))]
    pub fn with_affinity_granularity(
        platform: Platform,
        text_ranges: &[&NsTextRange],
        affinity: NsTextSelectionAffinity,
        granularity: NsTextSelectionGranularity,
    ) -> NsTextSelection {
        let _ = (text_ranges, affinity, granularity);
        platform.never()
    }

    /// `UIKit.NSTextSelection.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextSelection> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSTextSelection.init(range:affinity:granularity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(range:affinity:granularity:)")
    )]
    pub fn with_range_affinity_granularity(
        platform: Platform,
        range: &NsTextRange,
        affinity: NsTextSelectionAffinity,
        granularity: NsTextSelectionGranularity,
    ) -> NsTextSelection {
        let _ = (range, affinity, granularity);
        platform.never()
    }

    /// `UIKit.NSTextSelection.textRanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textRanges"))]
    pub fn text_ranges(&self) -> Vec<NsTextRange> {
        match self.absent {}
    }

    /// `UIKit.NSTextSelection.granularity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "granularity"))]
    pub fn granularity(&self) -> NsTextSelectionGranularity {
        match self.absent {}
    }

    /// `UIKit.NSTextSelection.affinity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "affinity"))]
    pub fn affinity(&self) -> NsTextSelectionAffinity {
        match self.absent {}
    }

    /// `UIKit.NSTextSelection.isTransient`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTransient"))]
    pub fn is_transient(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSTextSelection.anchorPositionOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchorPositionOffset"))]
    pub fn anchor_position_offset(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextSelection.anchorPositionOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchorPositionOffset", set))]
    pub fn set_anchor_position_offset(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextSelection.isLogical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLogical"))]
    pub fn is_logical(&self) -> bool {
        match self.absent {}
    }
}

impl NsTextSelection {
    /// Sets `UIKit.NSTextSelection.isLogical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLogical", set))]
    pub fn set_is_logical(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextSelection.textSelection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textSelection(_:)"))]
    pub fn text_selection(&self, text_ranges: &[&NsTextRange]) -> NsTextSelection {
        let _ = text_ranges;
        match self.absent {}
    }
}

/// `UIKit.NSTextSelection.Affinity`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.NSTextSelection.Affinity")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextSelectionAffinity {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "upstream"))]
    Upstream,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "downstream"))]
    Downstream,
}

/// `UIKit.NSTextSelection.Granularity`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.NSTextSelection.Granularity")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextSelectionGranularity {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "character"))]
    Character,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "word"))]
    Word,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "paragraph"))]
    Paragraph,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "line"))]
    Line,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sentence"))]
    Sentence,
}
