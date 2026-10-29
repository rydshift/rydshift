// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSComboBoxDelegate`, which a type conforms to through an adapter: `AnyNsComboBoxDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSComboBoxDelegate"))]
pub trait NsComboBoxDelegate: Sized + 'static {
    /// `AppKit.NSComboBoxDelegate.comboBoxSelectionDidChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "comboBoxSelectionDidChange(_:)")
    )]
    fn combo_box_selection_did_change(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSComboBoxDelegate.comboBoxSelectionIsChanging(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "comboBoxSelectionIsChanging(_:)")
    )]
    fn combo_box_selection_is_changing(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSComboBoxDelegate.comboBoxWillDismiss(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "comboBoxWillDismiss(_:)")
    )]
    fn combo_box_will_dismiss(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSComboBoxDelegate.comboBoxWillPopUp(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "comboBoxWillPopUp(_:)"))]
    fn combo_box_will_pop_up(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSComboBoxDelegate.control(_:didFailToFormatString:errorDescription:)`.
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

    /// `AppKit.NSComboBoxDelegate.control(_:didFailToValidatePartialString:errorDescription:)`.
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

    /// `AppKit.NSComboBoxDelegate.controlTextDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidBeginEditing(_:)")
    )]
    fn control_text_did_begin_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSComboBoxDelegate.controlTextDidChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidChange(_:)")
    )]
    fn control_text_did_change(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSComboBoxDelegate.controlTextDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidEndEditing(_:)")
    )]
    fn control_text_did_end_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSComboBoxDelegate.control(_:textShouldBeginEditing:)`.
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

    /// `AppKit.NSComboBoxDelegate.control(_:textShouldEndEditing:)`.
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

    /// `AppKit.NSComboBoxDelegate.textField(_:textView:candidates:forSelectedRange:)`.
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

    /// `AppKit.NSComboBoxDelegate.textField(_:textView:shouldSelectCandidateAt:)`.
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

/// `AppKit.NSComboButton`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSComboButton", main_actor)
)]
pub struct NsComboButton {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsComboButton {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsComboButton {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSComboButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsComboButton> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsComboButton) -> bool {
        let _ = other;
        match self.absent {}
    }
}
