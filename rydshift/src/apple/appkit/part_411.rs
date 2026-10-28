// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextFinder {
    /// `AppKit.NSTextFinder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextFinder {
        platform.never()
    }

    /// `AppKit.NSTextFinder.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsTextFinder {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTextFinder.performAction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performAction(_:)"))]
    pub fn perform_action(&self, op: NsTextFinderAction) {
        let _ = op;
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.validateAction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateAction(_:)"))]
    pub fn validate_action(&self, op: NsTextFinderAction) -> bool {
        let _ = op;
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.cancelFindIndicator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancelFindIndicator()"))]
    pub fn cancel_find_indicator(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.findIndicatorNeedsUpdate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "findIndicatorNeedsUpdate"))]
    pub fn find_indicator_needs_update(&self) -> bool {
        match self.absent {}
    }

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
}

impl NsTextFinder {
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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSTextFinder.Action"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextFinderAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "showFindInterface"))]
    ShowFindInterface,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "nextMatch"))]
    NextMatch,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "previousMatch"))]
    PreviousMatch,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "replaceAll"))]
    ReplaceAll,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "replace"))]
    Replace,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "replaceAndFind"))]
    ReplaceAndFind,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "setSearchString"))]
    SetSearchString,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "replaceAllInSelection"))]
    ReplaceAllInSelection,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectAll"))]
    SelectAll,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectAllInSelection"))]
    SelectAllInSelection,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hideFindInterface"))]
    HideFindInterface,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "showReplaceInterface"))]
    ShowReplaceInterface,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hideReplaceInterface"))]
    HideReplaceInterface,
}

/// `AppKit.NSTextFinder.MatchingType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTextFinder.MatchingType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextFinderMatchingType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "contains"))]
    Contains,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "startsWith"))]
    StartsWith,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fullWord"))]
    FullWord,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "endsWith"))]
    EndsWith,
}

/// `AppKit.NSTextInputContext`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextInputContext"))]
pub struct NsTextInputContext {
    pub(crate) absent: Absent,
}

impl Clone for NsTextInputContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextInputContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextInputContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextInputContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextInputContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}
