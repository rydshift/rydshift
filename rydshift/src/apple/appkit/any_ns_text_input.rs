// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSTextInput`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSTextInput"))]
pub struct AnyNsTextInput {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextInput {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextInput {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextInput) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTextInput {
    /// An object that conforms to `AppKit.NSTextInput` by `value`'s impl of `NsTextInput`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTextInput>(main: MainThread, value: T) -> AnyNsTextInput {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTextInput`, which a type conforms to through an adapter: `AnyNsTextInput::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSTextInput"))]
pub trait NsTextInput: Sized + 'static {}

/// `any AppKit.NSTextInputClient`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSTextInputClient"))]
pub struct AnyNsTextInputClient {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextInputClient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextInputClient {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextInputClient) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSTextInputContext`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextInputContext"))]
pub struct NsTextInputContext {
    pub(crate) absent: Absent,
}

impl Clone for NsTextInputContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextInputContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextInputContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextInputContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextInputContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextInputContext {
    /// `AppKit.NSTextInputContext.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> Option<NsTextInputContext> {
        platform.never()
    }

    /// `AppKit.NSTextInputContext.init(client:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(client:)"))]
    pub fn with_client(platform: Platform, client: &AnyNsTextInputClient) -> NsTextInputContext {
        let _ = client;
        platform.never()
    }

    /// `AppKit.NSTextInputContext.client`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "client"))]
    pub fn client(&self) -> AnyNsTextInputClient {
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.acceptsGlyphInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptsGlyphInfo"))]
    pub fn accepts_glyph_info(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextInputContext.acceptsGlyphInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptsGlyphInfo", set))]
    pub fn set_accepts_glyph_info(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.allowedInputSourceLocales`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedInputSourceLocales"))]
    pub fn allowed_input_source_locales(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextInputContext.allowedInputSourceLocales`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedInputSourceLocales", set)
    )]
    pub fn set_allowed_input_source_locales(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.activate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activate()"))]
    pub fn activate(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.deactivate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deactivate()"))]
    pub fn deactivate(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.handleEvent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "handleEvent(_:)"))]
    pub fn handle_event(&self, event: &NsEvent) -> bool {
        let _ = event;
        match self.absent {}
    }
}
