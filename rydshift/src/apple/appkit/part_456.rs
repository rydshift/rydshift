// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextFieldCell {
    /// `AppKit.NSTextFieldCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsTextFieldCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSTextFieldCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsTextFieldCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTextFieldCell.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFieldCell.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFieldCell.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor"))]
    pub fn text_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFieldCell.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor", set))]
    pub fn set_text_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.setUpFieldEditorAttributes(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setUpFieldEditorAttributes(_:)")
    )]
    pub fn set_up_field_editor_attributes(&self, text_obj: &NsText) -> NsText {
        let _ = text_obj;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.bezelStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelStyle"))]
    pub fn bezel_style(&self) -> NsTextFieldBezelStyle {
        match self.absent {}
    }
}

impl NsTextFieldCell {
    /// Sets `AppKit.NSTextFieldCell.bezelStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelStyle", set))]
    pub fn set_bezel_style(&self, value: NsTextFieldBezelStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString"))]
    pub fn placeholder_string(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFieldCell.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString", set))]
    pub fn set_placeholder_string(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString")
    )]
    pub fn placeholder_attributed_string(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFieldCell.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString", set)
    )]
    pub fn set_placeholder_attributed_string(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.setWantsNotificationForMarkedText(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setWantsNotificationForMarkedText(_:)")
    )]
    pub fn set_wants_notification_for_marked_text(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.allowedInputSourceLocales`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedInputSourceLocales"))]
    pub fn allowed_input_source_locales(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFieldCell.allowedInputSourceLocales`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedInputSourceLocales", set)
    )]
    pub fn set_allowed_input_source_locales(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTextFieldCell {
        main.never()
    }
}

/// `any AppKit.NSTextFieldDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextFieldDelegate")
)]
pub struct AnyNsTextFieldDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextFieldDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextFieldDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextFieldDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTextFieldDelegate {
    /// An object that conforms to `AppKit.NSTextFieldDelegate` by `value`'s impl of `NsTextFieldDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTextFieldDelegate>(main: MainThread, value: T) -> AnyNsTextFieldDelegate {
        let _ = value;
        main.never()
    }
}
