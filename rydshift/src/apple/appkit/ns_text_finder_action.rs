// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsTextInputContext {
    /// `AppKit.NSTextInputContext.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> Option<NsTextInputContext> {
        platform.never()
    }

    /// `AppKit.NSTextInputContext.acceptsGlyphInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptsGlyphInfo"))]
    pub fn accepts_glyph_info(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextInputContext.acceptsGlyphInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptsGlyphInfo", set))]
    pub fn set_accepts_glyph_info(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.allowedInputSourceLocales`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedInputSourceLocales"))]
    pub fn allowed_input_source_locales(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextInputContext.allowedInputSourceLocales`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedInputSourceLocales", set)
    )]
    pub fn set_allowed_input_source_locales(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.activate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activate()"))]
    pub fn activate(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.deactivate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deactivate()"))]
    pub fn deactivate(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.handleEvent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "handleEvent(_:)"))]
    pub fn handle_event(&self, event: &NsEvent) -> bool {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.discardMarkedText()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discardMarkedText()"))]
    pub fn discard_marked_text(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.invalidateCharacterCoordinates()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateCharacterCoordinates()")
    )]
    pub fn invalidate_character_coordinates(&self) {
        match self.absent {}
    }
}

impl NsTextInputContext {
    /// `AppKit.NSTextInputContext.textInputClientWillStartScrollingOrZooming()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textInputClientWillStartScrollingOrZooming()")
    )]
    pub fn text_input_client_will_start_scrolling_or_zooming(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.textInputClientDidEndScrollingOrZooming()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textInputClientDidEndScrollingOrZooming()")
    )]
    pub fn text_input_client_did_end_scrolling_or_zooming(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.textInputClientDidUpdateSelection()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "textInputClientDidUpdateSelection()",
            available = "macOS 15.4"
        )
    )]
    pub fn text_input_client_did_update_selection(&self, since: SinceMacos15_4) {
        let _ = since;
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.textInputClientDidScroll()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textInputClientDidScroll()", available = "macOS 15.4")
    )]
    pub fn text_input_client_did_scroll(&self, since: SinceMacos15_4) {
        let _ = since;
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.keyboardSelectionDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardSelectionDidChangeNotification")
    )]
    pub fn keyboard_selection_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

/// `AppKit.NSTextInputTraitType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSTextInputTraitType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextInputTraitType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "no"))]
    No,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "yes"))]
    Yes,
}
