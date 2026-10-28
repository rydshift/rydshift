// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSAdaptiveImageGlyph`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSAdaptiveImageGlyph"))]
pub struct NsAdaptiveImageGlyph {
    pub(crate) absent: Absent,
}

impl Clone for NsAdaptiveImageGlyph {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAdaptiveImageGlyph {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAdaptiveImageGlyph`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAdaptiveImageGlyph> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAdaptiveImageGlyph) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAdaptiveImageGlyph {
    /// `AppKit.NSAdaptiveImageGlyph.init(imageContent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageContent:)"))]
    pub fn with_image_content(platform: Platform, image_content: &[u8]) -> NsAdaptiveImageGlyph {
        let _ = image_content;
        platform.never()
    }

    /// `AppKit.NSAdaptiveImageGlyph.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsAdaptiveImageGlyph {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSAdaptiveImageGlyph.imageContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageContent"))]
    pub fn image_content(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `AppKit.NSAdaptiveImageGlyph.contentIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentIdentifier"))]
    pub fn content_identifier(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSAdaptiveImageGlyph.contentDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentDescription"))]
    pub fn content_description(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSAdaptiveImageGlyph.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSAdaptiveImageGlyph.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSAlert`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSAlert", main_actor))]
pub struct NsAlert {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsAlert {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsAlert {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAlert`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAlert> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAlert) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAlert {
    /// `AppKit.NSAlert.messageText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "messageText"))]
    pub fn message_text(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.messageText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "messageText", set))]
    pub fn set_message_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAlert.informativeText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "informativeText"))]
    pub fn informative_text(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.informativeText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "informativeText", set))]
    pub fn set_informative_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAlert.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icon"))]
    pub fn icon(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icon", set))]
    pub fn set_icon(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAlert.addButton(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addButton(withTitle:)"))]
    pub fn add_button(&self, title: &str) -> NsButton {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSAlert.buttons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttons"))]
    pub fn buttons(&self) -> Vec<NsButton> {
        match self.absent {}
    }

    /// `AppKit.NSAlert.alertStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alertStyle"))]
    pub fn alert_style(&self) -> NsAlertStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.alertStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alertStyle", set))]
    pub fn set_alert_style(&self, value: NsAlertStyle) {
        let _ = value;
        match self.absent {}
    }
}
