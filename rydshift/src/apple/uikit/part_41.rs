// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.NSTextSelection.init(_:affinity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:affinity:)"))]
    pub fn with_affinity(
        platform: Platform,
        location: &AnyNsTextLocation,
        affinity: NsTextSelectionAffinity,
    ) -> NsTextSelection {
        let _ = (location, affinity);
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
}

impl NsTextSelection {
    /// `UIKit.NSTextSelection.isLogical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLogical"))]
    pub fn is_logical(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextSelection.isLogical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLogical", set))]
    pub fn set_is_logical(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextSelection.secondarySelectionLocation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "secondarySelectionLocation")
    )]
    pub fn secondary_selection_location(&self) -> Option<AnyNsTextLocation> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextSelection.secondarySelectionLocation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "secondarySelectionLocation", set)
    )]
    pub fn set_secondary_selection_location(&self, value: Option<&AnyNsTextLocation>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextSelection.textSelection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textSelection(_:)"))]
    pub fn text_selection(&self, text_ranges: &[&NsTextRange]) -> NsTextSelection {
        let _ = text_ranges;
        match self.absent {}
    }

    /// `UIKit.NSTextSelection.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextSelection {
        platform.never()
    }

    /// `UIKit.NSTextSelection.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSTextSelection.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.NSTextSelection.Affinity`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.NSTextSelection.Affinity"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextSelectionAffinity(pub isize);

impl NsTextSelectionAffinity {
    /// `UIKit.NSTextSelection.Affinity.upstream`.
    pub const UPSTREAM: NsTextSelectionAffinity = NsTextSelectionAffinity(0);

    /// `UIKit.NSTextSelection.Affinity.downstream`.
    pub const DOWNSTREAM: NsTextSelectionAffinity = NsTextSelectionAffinity(1);
}

/// `any UIKit.NSTextSelectionDataSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSTextSelectionDataSource")
)]
pub struct AnyNsTextSelectionDataSource {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextSelectionDataSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextSelectionDataSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextSelectionDataSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.NSTextSelection.Granularity`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSTextSelection.Granularity")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextSelectionGranularity(pub isize);

impl NsTextSelectionGranularity {
    /// `UIKit.NSTextSelection.Granularity.character`.
    pub const CHARACTER: NsTextSelectionGranularity = NsTextSelectionGranularity(0);

    /// `UIKit.NSTextSelection.Granularity.word`.
    pub const WORD: NsTextSelectionGranularity = NsTextSelectionGranularity(1);

    /// `UIKit.NSTextSelection.Granularity.paragraph`.
    pub const PARAGRAPH: NsTextSelectionGranularity = NsTextSelectionGranularity(2);

    /// `UIKit.NSTextSelection.Granularity.line`.
    pub const LINE: NsTextSelectionGranularity = NsTextSelectionGranularity(3);

    /// `UIKit.NSTextSelection.Granularity.sentence`.
    pub const SENTENCE: NsTextSelectionGranularity = NsTextSelectionGranularity(4);
}
