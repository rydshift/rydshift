// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextFieldDelegate`, which a type conforms to through an adapter: `AnyNsTextFieldDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSTextFieldDelegate"))]
pub trait NsTextFieldDelegate: Sized + 'static {
    /// `AppKit.NSTextFieldDelegate.control(_:didFailToFormatString:errorDescription:)`.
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

    /// `AppKit.NSTextFieldDelegate.control(_:didFailToValidatePartialString:errorDescription:)`.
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

    /// `AppKit.NSTextFieldDelegate.controlTextDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidBeginEditing(_:)")
    )]
    fn control_text_did_begin_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSTextFieldDelegate.controlTextDidChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidChange(_:)")
    )]
    fn control_text_did_change(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSTextFieldDelegate.controlTextDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidEndEditing(_:)")
    )]
    fn control_text_did_end_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSTextFieldDelegate.control(_:textShouldBeginEditing:)`.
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

    /// `AppKit.NSTextFieldDelegate.control(_:textShouldEndEditing:)`.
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

    /// `AppKit.NSTextFieldDelegate.textField(_:textView:candidates:forSelectedRange:)`.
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

    /// `AppKit.NSTextFieldDelegate.textField(_:textView:shouldSelectCandidateAt:)`.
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

/// `AppKit.NSTextFinder`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextFinder"))]
pub struct NsTextFinder {
    pub(crate) absent: Absent,
}

impl Clone for NsTextFinder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextFinder {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextFinder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextFinder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextFinder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

    /// `AppKit.NSTextFinder.client`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "client"))]
    pub fn client(&self) -> Option<AnyNsTextFinderClient> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFinder.client`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "client", set))]
    pub fn set_client(&self, value: Option<&AnyNsTextFinderClient>) {
        let _ = value;
        match self.absent {}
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

    /// `AppKit.NSTextFinder.findBarContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "findBarContainer"))]
    pub fn find_bar_container(&self) -> Option<AnyNsTextFinderBarContainer> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFinder.findBarContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "findBarContainer", set))]
    pub fn set_find_bar_container(&self, value: Option<&AnyNsTextFinderBarContainer>) {
        let _ = value;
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
}
