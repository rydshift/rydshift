// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSMatrixDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSMatrixDelegate"))]
pub struct AnyNsMatrixDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsMatrixDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsMatrixDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsMatrixDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsMatrixDelegate {
    /// An object that conforms to `AppKit.NSMatrixDelegate` by `value`'s impl of `NsMatrixDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsMatrixDelegate>(main: MainThread, value: T) -> AnyNsMatrixDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSMatrixDelegate`, which a type conforms to through an adapter: `AnyNsMatrixDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSMatrixDelegate"))]
pub trait NsMatrixDelegate: Sized + 'static {
    /// `AppKit.NSMatrixDelegate.control(_:didFailToFormatString:errorDescription:)`.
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

    /// `AppKit.NSMatrixDelegate.control(_:didFailToValidatePartialString:errorDescription:)`.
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

    /// `AppKit.NSMatrixDelegate.controlTextDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidBeginEditing(_:)")
    )]
    fn control_text_did_begin_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSMatrixDelegate.controlTextDidChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidChange(_:)")
    )]
    fn control_text_did_change(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSMatrixDelegate.controlTextDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidEndEditing(_:)")
    )]
    fn control_text_did_end_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSMatrixDelegate.control(_:textShouldBeginEditing:)`.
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

    /// `AppKit.NSMatrixDelegate.control(_:textShouldEndEditing:)`.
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
}

/// `AppKit.NSMatrix.Mode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSMatrix.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsMatrixMode(pub usize);

impl NsMatrixMode {
    /// `AppKit.NSMatrix.Mode.radioModeMatrix`.
    pub const RADIO_MODE_MATRIX: NsMatrixMode = NsMatrixMode(0);

    /// `AppKit.NSMatrix.Mode.highlightModeMatrix`.
    pub const HIGHLIGHT_MODE_MATRIX: NsMatrixMode = NsMatrixMode(1);

    /// `AppKit.NSMatrix.Mode.listModeMatrix`.
    pub const LIST_MODE_MATRIX: NsMatrixMode = NsMatrixMode(2);

    /// `AppKit.NSMatrix.Mode.trackModeMatrix`.
    pub const TRACK_MODE_MATRIX: NsMatrixMode = NsMatrixMode(3);
}

/// `AppKit.NSMediaLibraryBrowserController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSMediaLibraryBrowserController")
)]
pub struct NsMediaLibraryBrowserController {
    pub(crate) absent: Absent,
}

impl Clone for NsMediaLibraryBrowserController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMediaLibraryBrowserController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMediaLibraryBrowserController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMediaLibraryBrowserController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMediaLibraryBrowserController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
