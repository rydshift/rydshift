// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSTokenFieldCellDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTokenFieldCellDelegate")
)]
pub struct AnyNsTokenFieldCellDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTokenFieldCellDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTokenFieldCellDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTokenFieldCellDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTokenFieldCellDelegate {
    /// An object that conforms to `AppKit.NSTokenFieldCellDelegate` by `value`'s impl of `NsTokenFieldCellDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTokenFieldCellDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsTokenFieldCellDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTokenFieldCellDelegate`, which a type conforms to through an adapter: `AnyNsTokenFieldCellDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSTokenFieldCellDelegate")
)]
pub trait NsTokenFieldCellDelegate: Sized + 'static {}

/// `any AppKit.NSTokenFieldDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTokenFieldDelegate")
)]
pub struct AnyNsTokenFieldDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTokenFieldDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTokenFieldDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTokenFieldDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTokenFieldDelegate {
    /// An object that conforms to `AppKit.NSTokenFieldDelegate` by `value`'s impl of `NsTokenFieldDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTokenFieldDelegate>(main: MainThread, value: T) -> AnyNsTokenFieldDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTokenFieldDelegate`, which a type conforms to through an adapter: `AnyNsTokenFieldDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSTokenFieldDelegate")
)]
pub trait NsTokenFieldDelegate: Sized + 'static {
    /// `AppKit.NSTokenFieldDelegate.control(_:didFailToFormatString:errorDescription:)`.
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

    /// `AppKit.NSTokenFieldDelegate.control(_:didFailToValidatePartialString:errorDescription:)`.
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

    /// `AppKit.NSTokenFieldDelegate.controlTextDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidBeginEditing(_:)")
    )]
    fn control_text_did_begin_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSTokenFieldDelegate.controlTextDidChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidChange(_:)")
    )]
    fn control_text_did_change(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSTokenFieldDelegate.controlTextDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidEndEditing(_:)")
    )]
    fn control_text_did_end_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSTokenFieldDelegate.control(_:textShouldBeginEditing:)`.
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

    /// `AppKit.NSTokenFieldDelegate.control(_:textShouldEndEditing:)`.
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

    /// `AppKit.NSTokenFieldDelegate.textField(_:textView:candidates:forSelectedRange:)`.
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

    /// `AppKit.NSTokenFieldDelegate.textField(_:textView:shouldSelectCandidateAt:)`.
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

/// `AppKit.NSTokenField.TokenStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSTokenField.TokenStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTokenFieldTokenStyle(pub usize);

impl NsTokenFieldTokenStyle {
    /// `AppKit.NSTokenField.TokenStyle.default`.
    pub const DEFAULT: NsTokenFieldTokenStyle = NsTokenFieldTokenStyle(0);

    /// `AppKit.NSTokenField.TokenStyle.none`.
    pub const NONE: NsTokenFieldTokenStyle = NsTokenFieldTokenStyle(1);

    /// `AppKit.NSTokenField.TokenStyle.rounded`.
    pub const ROUNDED: NsTokenFieldTokenStyle = NsTokenFieldTokenStyle(2);

    /// `AppKit.NSTokenField.TokenStyle.squared`.
    pub const SQUARED: NsTokenFieldTokenStyle = NsTokenFieldTokenStyle(3);

    /// `AppKit.NSTokenField.TokenStyle.plainSquared`.
    pub const PLAIN_SQUARED: NsTokenFieldTokenStyle = NsTokenFieldTokenStyle(4);
}
