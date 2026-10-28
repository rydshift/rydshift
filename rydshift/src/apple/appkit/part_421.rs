// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextSelection {
    /// Sets `AppKit.NSTextSelection.isLogical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLogical", set))]
    pub fn set_is_logical(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextSelection.textSelection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textSelection(_:)"))]
    pub fn text_selection(&self, text_ranges: &[&NsTextRange]) -> NsTextSelection {
        let _ = text_ranges;
        match self.absent {}
    }

    /// `AppKit.NSTextSelection.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSTextSelection.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSTextSelection.Affinity`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTextSelection.Affinity")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextSelectionAffinity {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "upstream"))]
    Upstream,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "downstream"))]
    Downstream,
}

/// `AppKit.NSTextSelection.Granularity`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTextSelection.Granularity")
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

/// `AppKit.NSTextSelectionNavigation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextSelectionNavigation")
)]
pub struct NsTextSelectionNavigation {
    pub(crate) absent: Absent,
}

impl Clone for NsTextSelectionNavigation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextSelectionNavigation {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextSelectionNavigation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextSelectionNavigation> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextSelectionNavigation) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextSelectionNavigation {
    /// `AppKit.NSTextSelectionNavigation.allowsNonContiguousRanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsNonContiguousRanges"))]
    pub fn allows_non_contiguous_ranges(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextSelectionNavigation.allowsNonContiguousRanges`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsNonContiguousRanges", set)
    )]
    pub fn set_allows_non_contiguous_ranges(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextSelectionNavigation.rotatesCoordinateSystemForLayoutOrientation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rotatesCoordinateSystemForLayoutOrientation")
    )]
    pub fn rotates_coordinate_system_for_layout_orientation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextSelectionNavigation.rotatesCoordinateSystemForLayoutOrientation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rotatesCoordinateSystemForLayoutOrientation", set)
    )]
    pub fn set_rotates_coordinate_system_for_layout_orientation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextSelectionNavigation.flushLayoutCache()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "flushLayoutCache()"))]
    pub fn flush_layout_cache(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextSelectionNavigation.destinationSelection(for:direction:destination:extending:confined:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "destinationSelection(for:direction:destination:extending:confined:)"
        )
    )]
    pub fn destination_selection(
        &self,
        text_selection: &NsTextSelection,
        direction: NsTextSelectionNavigationDirection,
        destination: NsTextSelectionNavigationDestination,
        extending: bool,
        confined: bool,
    ) -> Option<NsTextSelection> {
        let _ = (text_selection, direction, destination, extending, confined);
        match self.absent {}
    }

    /// `AppKit.NSTextSelectionNavigation.textSelection(for:enclosing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textSelection(for:enclosing:)")
    )]
    pub fn text_selection(
        &self,
        selection_granularity: NsTextSelectionGranularity,
        text_selection: &NsTextSelection,
    ) -> NsTextSelection {
        let _ = (selection_granularity, text_selection);
        match self.absent {}
    }

    /// `AppKit.NSTextSelectionNavigation.deletionRanges(for:direction:destination:allowsDecomposition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "deletionRanges(for:direction:destination:allowsDecomposition:)"
        )
    )]
    pub fn deletion_ranges(
        &self,
        text_selection: &NsTextSelection,
        direction: NsTextSelectionNavigationDirection,
        destination: NsTextSelectionNavigationDestination,
        allows_decomposition: bool,
    ) -> Vec<NsTextRange> {
        let _ = (text_selection, direction, destination, allows_decomposition);
        match self.absent {}
    }
}

/// `AppKit.NSTextSelectionNavigation.Destination`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTextSelectionNavigation.Destination")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextSelectionNavigationDestination {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "character"))]
    Character,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "word"))]
    Word,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "line"))]
    Line,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sentence"))]
    Sentence,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "paragraph"))]
    Paragraph,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "container"))]
    Container,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "document"))]
    Document,
}

/// `AppKit.NSTextSelectionNavigation.Direction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTextSelectionNavigation.Direction")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextSelectionNavigationDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "forward"))]
    Forward,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "backward"))]
    Backward,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "up"))]
    Up,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "down"))]
    Down,
}
