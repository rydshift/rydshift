// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTokenField`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTokenField", main_actor)
)]
pub struct NsTokenField {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTokenField {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTokenField {
    /// The value as a `AppKit.NSTextField`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_field(&self) -> NsTextField {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSTokenField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTokenField> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTokenField) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTokenField {
    /// `AppKit.NSTokenField.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTokenFieldDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTokenField.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTokenFieldDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTokenField.tokenStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenStyle"))]
    pub fn token_style(&self) -> NsTokenFieldTokenStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTokenField.tokenStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenStyle", set))]
    pub fn set_token_style(&self, value: NsTokenFieldTokenStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTokenField.completionDelay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completionDelay"))]
    pub fn completion_delay(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTokenField.completionDelay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completionDelay", set))]
    pub fn set_completion_delay(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTokenField.defaultCompletionDelay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultCompletionDelay")
    )]
    pub fn default_completion_delay(main: MainThread) -> f64 {
        main.never()
    }

    /// `AppKit.NSTokenField.tokenizingCharacterSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenizingCharacterSet"))]
    pub fn tokenizing_character_set(&self) -> Option<CharacterSet> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTokenField.tokenizingCharacterSet`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tokenizingCharacterSet", set)
    )]
    pub fn set_tokenizing_character_set(&self, value: Option<&CharacterSet>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTokenField.defaultTokenizingCharacterSet`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultTokenizingCharacterSet")
    )]
    pub fn default_tokenizing_character_set(main: MainThread) -> CharacterSet {
        main.never()
    }
}

impl NsTokenField {
    /// `AppKit.NSTokenField.init(labelWithString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(labelWithString:)"))]
    pub fn with_label_with_string(main: MainThread, string_value: &str) -> NsTokenField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSTokenField.init(wrappingLabelWithString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(wrappingLabelWithString:)")
    )]
    pub fn with_wrapping_label_with_string(main: MainThread, string_value: &str) -> NsTokenField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSTokenField.init(labelWithAttributedString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(labelWithAttributedString:)")
    )]
    pub fn with_label_with_attributed_string(
        main: MainThread,
        attributed_string_value: &NsAttributedString,
    ) -> NsTokenField {
        let _ = attributed_string_value;
        main.never()
    }

    /// `AppKit.NSTokenField.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(main: MainThread, string_value: &str) -> NsTokenField {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSTokenField.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsTokenField {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSTokenField.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTokenField> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTokenField.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTokenField {
        main.never()
    }
}
