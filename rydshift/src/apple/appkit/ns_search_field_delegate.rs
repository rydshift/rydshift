// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSSearchFieldDelegate`, which a type conforms to through an adapter: `AnyNsSearchFieldDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSSearchFieldDelegate")
)]
pub trait NsSearchFieldDelegate: Sized + 'static {
    optional_requirement!("control(_:didFailToFormatString:errorDescription:)" fn control_did_fail_to_format_string_error_description(&self, main: MainThread, control: NsControl, string: String, error: Option<String>) -> bool);
    optional_requirement!("control(_:didFailToValidatePartialString:errorDescription:)" fn control_did_fail_to_validate_partial_string_error_description(&self, main: MainThread, control: NsControl, string: String, error: Option<String>));
    optional_requirement!("controlTextDidBeginEditing(_:)" fn control_text_did_begin_editing(&self, main: MainThread, obj: Notification));
    optional_requirement!("controlTextDidChange(_:)" fn control_text_did_change(&self, main: MainThread, obj: Notification));
    optional_requirement!("controlTextDidEndEditing(_:)" fn control_text_did_end_editing(&self, main: MainThread, obj: Notification));
    optional_requirement!("control(_:textShouldBeginEditing:)" fn control_text_should_begin_editing(&self, main: MainThread, control: NsControl, field_editor: NsText) -> bool);
    optional_requirement!("control(_:textShouldEndEditing:)" fn control_text_should_end_editing(&self, main: MainThread, control: NsControl, field_editor: NsText) -> bool);
    optional_requirement!("searchFieldDidEndSearching(_:)" fn search_field_did_end_searching(&self, main: MainThread, sender: NsSearchField));
    optional_requirement!("searchFieldDidStartSearching(_:)" fn search_field_did_start_searching(&self, main: MainThread, sender: NsSearchField));
    optional_requirement!("textField(_:textView:candidates:forSelectedRange:)" fn text_field_text_view_candidates_for_selected_range(&self, main: MainThread, text_field: NsTextField, text_view: NsTextView, candidates: Vec<NsTextCheckingResult>, selected_range: NsRange) -> Vec<NsTextCheckingResult>);
    optional_requirement!("textField(_:textView:shouldSelectCandidateAt:)" fn text_field_text_view_should_select_candidate_at(&self, main: MainThread, text_field: NsTextField, text_view: NsTextView, index: isize) -> bool);
}

/// `AppKit.NSSearchToolbarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSearchToolbarItem", main_actor)
)]
pub struct NsSearchToolbarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSearchToolbarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSearchToolbarItem {
    /// The value as a `AppKit.NSToolbarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_toolbar_item(&self) -> NsToolbarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSearchToolbarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSearchToolbarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSearchToolbarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSearchToolbarItem {
    /// `AppKit.NSSearchToolbarItem.searchField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchField"))]
    pub fn search_field(&self) -> NsSearchField {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchToolbarItem.searchField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchField", set))]
    pub fn set_search_field(&self, value: &NsSearchField) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchToolbarItem.resignsFirstResponderWithCancel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "resignsFirstResponderWithCancel")
    )]
    pub fn resigns_first_responder_with_cancel(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchToolbarItem.resignsFirstResponderWithCancel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "resignsFirstResponderWithCancel", set)
    )]
    pub fn set_resigns_first_responder_with_cancel(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchToolbarItem.preferredWidthForSearchField`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredWidthForSearchField")
    )]
    pub fn preferred_width_for_search_field(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSearchToolbarItem.preferredWidthForSearchField`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredWidthForSearchField", set)
    )]
    pub fn set_preferred_width_for_search_field(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSearchToolbarItem.beginSearchInteraction()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginSearchInteraction()"))]
    pub fn begin_search_interaction(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSearchToolbarItem.endSearchInteraction()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endSearchInteraction()"))]
    pub fn end_search_interaction(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSearchToolbarItem.init(itemIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(itemIdentifier:)"))]
    pub fn with_item_identifier(
        main: MainThread,
        item_identifier: &NsToolbarItemIdentifier,
    ) -> NsSearchToolbarItem {
        let _ = item_identifier;
        main.never()
    }

    /// `AppKit.NSSearchToolbarItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSearchToolbarItem {
        main.never()
    }
}
