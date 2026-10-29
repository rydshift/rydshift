// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSTextSelectionNavigation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSTextSelectionNavigation")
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

    /// The value, where `object` is a `UIKit.NSTextSelectionNavigation`.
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
    /// `UIKit.NSTextSelectionNavigation.init(dataSource:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(dataSource:)"))]
    pub fn with_data_source(
        platform: Platform,
        data_source: &AnyNsTextSelectionDataSource,
    ) -> NsTextSelectionNavigation {
        let _ = data_source;
        platform.never()
    }

    /// `UIKit.NSTextSelectionNavigation.textSelectionDataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textSelectionDataSource"))]
    pub fn text_selection_data_source(&self) -> Option<AnyNsTextSelectionDataSource> {
        match self.absent {}
    }

    /// `UIKit.NSTextSelectionNavigation.allowsNonContiguousRanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsNonContiguousRanges"))]
    pub fn allows_non_contiguous_ranges(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextSelectionNavigation.allowsNonContiguousRanges`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsNonContiguousRanges", set)
    )]
    pub fn set_allows_non_contiguous_ranges(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextSelectionNavigation.rotatesCoordinateSystemForLayoutOrientation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rotatesCoordinateSystemForLayoutOrientation")
    )]
    pub fn rotates_coordinate_system_for_layout_orientation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextSelectionNavigation.rotatesCoordinateSystemForLayoutOrientation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rotatesCoordinateSystemForLayoutOrientation", set)
    )]
    pub fn set_rotates_coordinate_system_for_layout_orientation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextSelectionNavigation.flushLayoutCache()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "flushLayoutCache()"))]
    pub fn flush_layout_cache(&self) {
        match self.absent {}
    }

    /// `UIKit.NSTextSelectionNavigation.destinationSelection(for:direction:destination:extending:confined:)`.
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

    /// `UIKit.NSTextSelectionNavigation.textSelections(interactingAt:inContainerAt:anchors:modifiers:selecting:bounds:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "textSelections(interactingAt:inContainerAt:anchors:modifiers:selecting:bounds:)"
        )
    )]
    pub fn text_selections(
        &self,
        point: CgPoint,
        container_location: &AnyNsTextLocation,
        anchors: &[&NsTextSelection],
        modifiers: NsTextSelectionNavigationModifier,
        selecting: bool,
        bounds: CgRect,
    ) -> Vec<NsTextSelection> {
        let _ = (
            point,
            container_location,
            anchors,
            modifiers,
            selecting,
            bounds,
        );
        match self.absent {}
    }

    /// `UIKit.NSTextSelectionNavigation.textSelection(for:enclosing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textSelection(for:enclosing:)")
    )]
    pub fn text_selection_for_enclosing(
        &self,
        selection_granularity: NsTextSelectionGranularity,
        text_selection: &NsTextSelection,
    ) -> NsTextSelection {
        let _ = (selection_granularity, text_selection);
        match self.absent {}
    }
}

impl NsTextSelectionNavigation {
    /// `UIKit.NSTextSelectionNavigation.textSelection(for:enclosing:inContainerAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textSelection(for:enclosing:inContainerAt:)")
    )]
    pub fn text_selection_for_enclosing_in_container_at(
        &self,
        selection_granularity: NsTextSelectionGranularity,
        point: CgPoint,
        location: &AnyNsTextLocation,
    ) -> Option<NsTextSelection> {
        let _ = (selection_granularity, point, location);
        match self.absent {}
    }

    /// `UIKit.NSTextSelectionNavigation.resolvedInsertionLocation(for:writingDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "resolvedInsertionLocation(for:writingDirection:)")
    )]
    pub fn resolved_insertion_location(
        &self,
        text_selection: &NsTextSelection,
        writing_direction: NsTextSelectionNavigationWritingDirection,
    ) -> Option<AnyNsTextLocation> {
        let _ = (text_selection, writing_direction);
        match self.absent {}
    }

    /// `UIKit.NSTextSelectionNavigation.deletionRanges(for:direction:destination:allowsDecomposition:)`.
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

/// `UIKit.NSTextSelectionNavigation.Destination`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSTextSelectionNavigation.Destination")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextSelectionNavigationDestination(pub isize);

impl NsTextSelectionNavigationDestination {
    /// `UIKit.NSTextSelectionNavigation.Destination.character`.
    pub const CHARACTER: NsTextSelectionNavigationDestination =
        NsTextSelectionNavigationDestination(0);

    /// `UIKit.NSTextSelectionNavigation.Destination.word`.
    pub const WORD: NsTextSelectionNavigationDestination = NsTextSelectionNavigationDestination(1);

    /// `UIKit.NSTextSelectionNavigation.Destination.line`.
    pub const LINE: NsTextSelectionNavigationDestination = NsTextSelectionNavigationDestination(2);

    /// `UIKit.NSTextSelectionNavigation.Destination.sentence`.
    pub const SENTENCE: NsTextSelectionNavigationDestination =
        NsTextSelectionNavigationDestination(3);

    /// `UIKit.NSTextSelectionNavigation.Destination.paragraph`.
    pub const PARAGRAPH: NsTextSelectionNavigationDestination =
        NsTextSelectionNavigationDestination(4);

    /// `UIKit.NSTextSelectionNavigation.Destination.container`.
    pub const CONTAINER: NsTextSelectionNavigationDestination =
        NsTextSelectionNavigationDestination(5);

    /// `UIKit.NSTextSelectionNavigation.Destination.document`.
    pub const DOCUMENT: NsTextSelectionNavigationDestination =
        NsTextSelectionNavigationDestination(6);
}

/// `UIKit.NSTextSelectionNavigation.Direction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSTextSelectionNavigation.Direction")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextSelectionNavigationDirection(pub isize);
