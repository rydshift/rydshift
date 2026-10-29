// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsControlImagePosition {
    /// `AppKit.NSControl.ImagePosition.noImage`.
    pub const NO_IMAGE: NsControlImagePosition = NsControlImagePosition(0);

    /// `AppKit.NSControl.ImagePosition.imageOnly`.
    pub const IMAGE_ONLY: NsControlImagePosition = NsControlImagePosition(1);

    /// `AppKit.NSControl.ImagePosition.imageLeft`.
    pub const IMAGE_LEFT: NsControlImagePosition = NsControlImagePosition(2);

    /// `AppKit.NSControl.ImagePosition.imageRight`.
    pub const IMAGE_RIGHT: NsControlImagePosition = NsControlImagePosition(3);

    /// `AppKit.NSControl.ImagePosition.imageBelow`.
    pub const IMAGE_BELOW: NsControlImagePosition = NsControlImagePosition(4);

    /// `AppKit.NSControl.ImagePosition.imageAbove`.
    pub const IMAGE_ABOVE: NsControlImagePosition = NsControlImagePosition(5);

    /// `AppKit.NSControl.ImagePosition.imageOverlaps`.
    pub const IMAGE_OVERLAPS: NsControlImagePosition = NsControlImagePosition(6);

    /// `AppKit.NSControl.ImagePosition.imageLeading`.
    pub const IMAGE_LEADING: NsControlImagePosition = NsControlImagePosition(7);

    /// `AppKit.NSControl.ImagePosition.imageTrailing`.
    pub const IMAGE_TRAILING: NsControlImagePosition = NsControlImagePosition(8);
}

/// `AppKit.NSControl.StateValue`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSControl.StateValue")
)]
pub struct NsControlStateValue {
    pub(crate) absent: Absent,
}

impl Clone for NsControlStateValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsControlStateValue {
    /// `AppKit.NSControl.StateValue.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: isize) -> NsControlStateValue {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSControl.StateValue.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> NsControlStateValue {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSControl.StateValue.mixed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mixed", main_actor))]
    pub fn mixed(main: MainThread) -> NsControlStateValue {
        main.never()
    }

    /// `AppKit.NSControl.StateValue.off`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "off", main_actor))]
    pub fn off(main: MainThread) -> NsControlStateValue {
        main.never()
    }

    /// `AppKit.NSControl.StateValue.on`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "on", main_actor))]
    pub fn on(main: MainThread) -> NsControlStateValue {
        main.never()
    }
}

/// `any AppKit.NSControlTextEditingDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSControlTextEditingDelegate")
)]
pub struct AnyNsControlTextEditingDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsControlTextEditingDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsControlTextEditingDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsControlTextEditingDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsControlTextEditingDelegate {
    /// An object that conforms to `AppKit.NSControlTextEditingDelegate` by `value`'s impl of `NsControlTextEditingDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsControlTextEditingDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsControlTextEditingDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSControlTextEditingDelegate`, which a type conforms to through an adapter: `AnyNsControlTextEditingDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSControlTextEditingDelegate")
)]
pub trait NsControlTextEditingDelegate: Sized + 'static {
    /// `AppKit.NSControlTextEditingDelegate.control(_:didFailToFormatString:errorDescription:)`.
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

    /// `AppKit.NSControlTextEditingDelegate.control(_:didFailToValidatePartialString:errorDescription:)`.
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

    /// `AppKit.NSControlTextEditingDelegate.controlTextDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidBeginEditing(_:)")
    )]
    fn control_text_did_begin_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSControlTextEditingDelegate.controlTextDidChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidChange(_:)")
    )]
    fn control_text_did_change(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSControlTextEditingDelegate.controlTextDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "controlTextDidEndEditing(_:)")
    )]
    fn control_text_did_end_editing(&self, main: MainThread, obj: Notification) {
        let _ = obj;
        main.never()
    }

    /// `AppKit.NSControlTextEditingDelegate.control(_:textShouldBeginEditing:)`.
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

    /// `AppKit.NSControlTextEditingDelegate.control(_:textShouldEndEditing:)`.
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

/// `AppKit.NSControlTint`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSControlTint"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsControlTint(pub usize);
