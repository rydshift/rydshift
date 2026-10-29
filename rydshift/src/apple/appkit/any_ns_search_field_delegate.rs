// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSSearchFieldDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSSearchFieldDelegate")
)]
pub struct AnyNsSearchFieldDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSearchFieldDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSearchFieldDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSearchFieldDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsSearchFieldDelegate {
    /// An object that conforms to `AppKit.NSSearchFieldDelegate` by `value`'s impl of `NsSearchFieldDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsSearchFieldDelegate>(main: MainThread, value: T) -> AnyNsSearchFieldDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSSearchFieldDelegate`, which a type conforms to through an adapter: `AnyNsSearchFieldDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSSearchFieldDelegate")
)]
pub trait NsSearchFieldDelegate: Sized + 'static {
    /// `AppKit.NSSearchFieldDelegate.control(_:didFailToFormatString:errorDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "control(_:didFailToFormatString:errorDescription:)")
    )]
    fn control_did_fail_to_format_string_error_description(
        &self,
        main: MainThread,
        control: NsControl,
        string: String,
        error: Option<String>,
    ) -> bool {
        let _ = (control, string, error);
        main.never()
    }

    /// `AppKit.NSSearchFieldDelegate.control(_:didFailToValidatePartialString:errorDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "control(_:didFailToValidatePartialString:errorDescription:)"
        )
    )]
    fn control_did_fail_to_validate_partial_string_error_description(
        &self,
        main: MainThread,
        control: NsControl,
        string: String,
        error: Option<String>,
    ) {
        let _ = (control, string, error);
        main.never()
    }

    /// `AppKit.NSSearchFieldDelegate.controlTextDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidBeginEditing(_:)")
    )]
    fn control_text_did_begin_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSSearchFieldDelegate.controlTextDidChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidChange(_:)")
    )]
    fn control_text_did_change(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSSearchFieldDelegate.controlTextDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidEndEditing(_:)")
    )]
    fn control_text_did_end_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSSearchFieldDelegate.control(_:textShouldBeginEditing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "control(_:textShouldBeginEditing:)")
    )]
    fn control_text_should_begin_editing(
        &self,
        main: MainThread,
        control: NsControl,
        field_editor: NsText,
    ) -> bool {
        let _ = (control, field_editor);
        main.never()
    }

    /// `AppKit.NSSearchFieldDelegate.control(_:textShouldEndEditing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "control(_:textShouldEndEditing:)")
    )]
    fn control_text_should_end_editing(
        &self,
        main: MainThread,
        control: NsControl,
        field_editor: NsText,
    ) -> bool {
        let _ = (control, field_editor);
        main.never()
    }

    /// `AppKit.NSSearchFieldDelegate.searchFieldDidEndSearching(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchFieldDidEndSearching(_:)")
    )]
    fn search_field_did_end_searching(&self, main: MainThread, sender: NsSearchField) {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSSearchFieldDelegate.searchFieldDidStartSearching(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchFieldDidStartSearching(_:)")
    )]
    fn search_field_did_start_searching(&self, main: MainThread, sender: NsSearchField) {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSSearchFieldDelegate.textField(_:textView:candidates:forSelectedRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textField(_:textView:candidates:forSelectedRange:)")
    )]
    fn text_field_text_view_candidates_for_selected_range(
        &self,
        main: MainThread,
        text_field: NsTextField,
        text_view: NsTextView,
        candidates: Vec<NsTextCheckingResult>,
        selected_range: NsRange,
    ) -> Vec<NsTextCheckingResult> {
        let _ = (text_field, text_view, candidates, selected_range);
        main.never()
    }

    /// `AppKit.NSSearchFieldDelegate.textField(_:textView:shouldSelectCandidateAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textField(_:textView:shouldSelectCandidateAt:)")
    )]
    fn text_field_text_view_should_select_candidate_at(
        &self,
        main: MainThread,
        text_field: NsTextField,
        text_view: NsTextView,
        index: isize,
    ) -> bool {
        let _ = (text_field, text_view, index);
        main.never()
    }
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
