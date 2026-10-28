// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    optional_requirement!("control(_:didFailToFormatString:errorDescription:)" fn control_did_fail_to_format_string_error_description(&self, main: MainThread, control: NsControl, string: String, error: Option<String>) -> bool);
    optional_requirement!("control(_:didFailToValidatePartialString:errorDescription:)" fn control_did_fail_to_validate_partial_string_error_description(&self, main: MainThread, control: NsControl, string: String, error: Option<String>));
    optional_requirement!("controlTextDidBeginEditing(_:)" fn control_text_did_begin_editing(&self, main: MainThread, obj: Notification));
    optional_requirement!("controlTextDidChange(_:)" fn control_text_did_change(&self, main: MainThread, obj: Notification));
    optional_requirement!("controlTextDidEndEditing(_:)" fn control_text_did_end_editing(&self, main: MainThread, obj: Notification));
    optional_requirement!("control(_:textShouldBeginEditing:)" fn control_text_should_begin_editing(&self, main: MainThread, control: NsControl, field_editor: NsText) -> bool);
    optional_requirement!("control(_:textShouldEndEditing:)" fn control_text_should_end_editing(&self, main: MainThread, control: NsControl, field_editor: NsText) -> bool);
    optional_requirement!("textField(_:textView:candidates:forSelectedRange:)" fn text_field_text_view_candidates_for_selected_range(&self, main: MainThread, text_field: NsTextField, text_view: NsTextView, candidates: Vec<NsTextCheckingResult>, selected_range: NsRange) -> Vec<NsTextCheckingResult>);
    optional_requirement!("textField(_:textView:shouldSelectCandidateAt:)" fn text_field_text_view_should_select_candidate_at(&self, main: MainThread, text_field: NsTextField, text_view: NsTextView, index: isize) -> bool);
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

/// `AppKit.NSToolbar`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSToolbar", main_actor))]
pub struct NsToolbar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsToolbar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsToolbar {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSToolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsToolbar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsToolbar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsToolbar {
    /// `AppKit.NSToolbar.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsToolbar {
        main.never()
    }

    /// `AppKit.NSToolbar.insertItem(withItemIdentifier:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertItem(withItemIdentifier:at:)")
    )]
    pub fn insert_item(&self, item_identifier: &NsToolbarItemIdentifier, index: isize) {
        let _ = (item_identifier, index);
        match self.absent {}
    }

    /// `AppKit.NSToolbar.removeItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(at:)"))]
    pub fn remove_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.removeItem(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(identifier:)"))]
    pub fn remove_item_identifier(&self, item_identifier: &NsToolbarItemIdentifier) {
        let _ = item_identifier;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsToolbarDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsToolbarDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible"))]
    pub fn is_visible(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible", set))]
    pub fn set_is_visible(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.runCustomizationPalette(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runCustomizationPalette(_:)"))]
    pub fn run_customization_palette(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.customizationPaletteIsRunning`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customizationPaletteIsRunning")
    )]
    pub fn customization_palette_is_running(&self) -> bool {
        match self.absent {}
    }
}
