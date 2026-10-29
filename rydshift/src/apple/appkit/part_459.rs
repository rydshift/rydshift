// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextFinder {
    /// Sets `AppKit.NSTextFinder.findIndicatorNeedsUpdate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "findIndicatorNeedsUpdate", set)
    )]
    pub fn set_find_indicator_needs_update(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.isIncrementalSearchingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isIncrementalSearchingEnabled")
    )]
    pub fn is_incremental_searching_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFinder.isIncrementalSearchingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isIncrementalSearchingEnabled", set)
    )]
    pub fn set_is_incremental_searching_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.incrementalSearchingShouldDimContentView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "incrementalSearchingShouldDimContentView")
    )]
    pub fn incremental_searching_should_dim_content_view(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFinder.incrementalSearchingShouldDimContentView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "incrementalSearchingShouldDimContentView", set)
    )]
    pub fn set_incremental_searching_should_dim_content_view(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.incrementalMatchRanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "incrementalMatchRanges"))]
    pub fn incremental_match_ranges(&self) -> Vec<NsValue> {
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.drawIncrementalMatchHighlight(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "drawIncrementalMatchHighlight(in:)")
    )]
    pub fn draw_incremental_match_highlight(platform: Platform, rect: CgRect) {
        let _ = rect;
        platform.never()
    }

    /// `AppKit.NSTextFinder.noteClientStringWillChange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "noteClientStringWillChange()")
    )]
    pub fn note_client_string_will_change(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSTextFinder.Action`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSTextFinder.Action"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextFinderAction(pub isize);

impl NsTextFinderAction {
    /// `AppKit.NSTextFinder.Action.showFindInterface`.
    pub const SHOW_FIND_INTERFACE: NsTextFinderAction = NsTextFinderAction(1);

    /// `AppKit.NSTextFinder.Action.nextMatch`.
    pub const NEXT_MATCH: NsTextFinderAction = NsTextFinderAction(2);

    /// `AppKit.NSTextFinder.Action.previousMatch`.
    pub const PREVIOUS_MATCH: NsTextFinderAction = NsTextFinderAction(3);

    /// `AppKit.NSTextFinder.Action.replaceAll`.
    pub const REPLACE_ALL: NsTextFinderAction = NsTextFinderAction(4);

    /// `AppKit.NSTextFinder.Action.replace`.
    pub const REPLACE: NsTextFinderAction = NsTextFinderAction(5);

    /// `AppKit.NSTextFinder.Action.replaceAndFind`.
    pub const REPLACE_AND_FIND: NsTextFinderAction = NsTextFinderAction(6);

    /// `AppKit.NSTextFinder.Action.setSearchString`.
    pub const SET_SEARCH_STRING: NsTextFinderAction = NsTextFinderAction(7);

    /// `AppKit.NSTextFinder.Action.replaceAllInSelection`.
    pub const REPLACE_ALL_IN_SELECTION: NsTextFinderAction = NsTextFinderAction(8);

    /// `AppKit.NSTextFinder.Action.selectAll`.
    pub const SELECT_ALL: NsTextFinderAction = NsTextFinderAction(9);

    /// `AppKit.NSTextFinder.Action.selectAllInSelection`.
    pub const SELECT_ALL_IN_SELECTION: NsTextFinderAction = NsTextFinderAction(10);

    /// `AppKit.NSTextFinder.Action.hideFindInterface`.
    pub const HIDE_FIND_INTERFACE: NsTextFinderAction = NsTextFinderAction(11);

    /// `AppKit.NSTextFinder.Action.showReplaceInterface`.
    pub const SHOW_REPLACE_INTERFACE: NsTextFinderAction = NsTextFinderAction(12);

    /// `AppKit.NSTextFinder.Action.hideReplaceInterface`.
    pub const HIDE_REPLACE_INTERFACE: NsTextFinderAction = NsTextFinderAction(13);
}

/// `any AppKit.NSTextFinderBarContainer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextFinderBarContainer")
)]
pub struct AnyNsTextFinderBarContainer {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextFinderBarContainer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextFinderBarContainer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextFinderBarContainer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any AppKit.NSTextFinderClient`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSTextFinderClient"))]
pub struct AnyNsTextFinderClient {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextFinderClient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextFinderClient {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextFinderClient) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTextFinderClient {
    /// An object that conforms to `AppKit.NSTextFinderClient` by `value`'s impl of `NsTextFinderClient`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTextFinderClient>(main: MainThread, value: T) -> AnyNsTextFinderClient {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTextFinderClient`, which a type conforms to through an adapter: `AnyNsTextFinderClient::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSTextFinderClient"))]
pub trait NsTextFinderClient: Sized + 'static {}

/// `AppKit.NSTextFinder.MatchingType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextFinder.MatchingType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextFinderMatchingType(pub isize);

impl NsTextFinderMatchingType {
    /// `AppKit.NSTextFinder.MatchingType.contains`.
    pub const CONTAINS: NsTextFinderMatchingType = NsTextFinderMatchingType(0);

    /// `AppKit.NSTextFinder.MatchingType.startsWith`.
    pub const STARTS_WITH: NsTextFinderMatchingType = NsTextFinderMatchingType(1);

    /// `AppKit.NSTextFinder.MatchingType.fullWord`.
    pub const FULL_WORD: NsTextFinderMatchingType = NsTextFinderMatchingType(2);

    /// `AppKit.NSTextFinder.MatchingType.endsWith`.
    pub const ENDS_WITH: NsTextFinderMatchingType = NsTextFinderMatchingType(3);
}
