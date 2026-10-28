// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextField {
    /// `AppKit.NSTextField.init(wrappingLabelWithString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(wrappingLabelWithString:)")
    )]
    pub fn with_wrapping_label_with_string(main: MainThread, string_value: &str) -> NsTextField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSTextField.init(labelWithAttributedString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(labelWithAttributedString:)")
    )]
    pub fn with_label_with_attributed_string(
        main: MainThread,
        attributed_string_value: &NsAttributedString,
    ) -> NsTextField {
        let _ = attributed_string_value;
        main.never()
    }

    /// `AppKit.NSTextField.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(main: MainThread, string_value: &str) -> NsTextField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSTextField.allowsEditingTextAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsEditingTextAttributes")
    )]
    pub fn allows_editing_text_attributes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.allowsEditingTextAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsEditingTextAttributes", set)
    )]
    pub fn set_allows_editing_text_attributes(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.importsGraphics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "importsGraphics"))]
    pub fn imports_graphics(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.importsGraphics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "importsGraphics", set))]
    pub fn set_imports_graphics(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsTextField {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSTextField.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTextField> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTextField.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTextField {
        main.never()
    }
}

impl NsTextField {
    /// `AppKit.NSTextField.accessibilityString(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityString(for:)"))]
    pub fn accessibility_string(&self, range: NsRange) -> Option<String> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextField.accessibilityLine(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLine(for:)"))]
    pub fn accessibility_line(&self, index: isize) -> isize {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSTextField.accessibilityRange(forLine:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRange(forLine:)")
    )]
    pub fn accessibility_range(&self, line_number: isize) -> NsRange {
        let _ = line_number;
        match self.absent {}
    }

    /// `AppKit.NSTextField.accessibilityFrame(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFrame(for:)"))]
    pub fn accessibility_frame(&self, range: NsRange) -> CgRect {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextField.accessibilityValue()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityValue()"))]
    pub fn accessibility_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSTextField.accessibilityAttributedString(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAttributedString(for:)")
    )]
    pub fn accessibility_attributed_string(&self, range: NsRange) -> Option<NsAttributedString> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextField.accessibilityVisibleCharacterRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityVisibleCharacterRange()")
    )]
    pub fn accessibility_visible_character_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTextField.contentType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentType"))]
    pub fn content_type(&self) -> Option<NsTextContentType> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.contentType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentType", set))]
    pub fn set_content_type(&self, value: Option<&NsTextContentType>) {
        let _ = value;
        match self.absent {}
    }
}

/// `AppKit.NSTextField.BezelStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTextField.BezelStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextFieldBezelStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "squareBezel"))]
    SquareBezel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "roundedBezel"))]
    RoundedBezel,
}

/// `AppKit.NSTextFieldCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextFieldCell", main_actor)
)]
pub struct NsTextFieldCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTextFieldCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTextFieldCell {
    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextFieldCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextFieldCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextFieldCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}
