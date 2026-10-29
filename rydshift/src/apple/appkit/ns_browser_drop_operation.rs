// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSBrowser.DropOperation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSBrowser.DropOperation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBrowserDropOperation(pub usize);

impl NsBrowserDropOperation {
    /// `AppKit.NSBrowser.DropOperation.on`.
    pub const ON: NsBrowserDropOperation = NsBrowserDropOperation(0);

    /// `AppKit.NSBrowser.DropOperation.above`.
    pub const ABOVE: NsBrowserDropOperation = NsBrowserDropOperation(1);
}

/// `AppKit.NSButton`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSButton", main_actor))]
pub struct NsButton {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsButton {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsButton {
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

    /// The value, where `object` is a `AppKit.NSButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsButton> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsButton) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsButton {
    /// `AppKit.NSButton.setButtonType(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setButtonType(_:)"))]
    pub fn set_button_type(&self, type_: NsButtonButtonType) {
        let _ = type_;
        match self.absent {}
    }

    /// `AppKit.NSButton.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.alternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateTitle"))]
    pub fn alternate_title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.alternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateTitle", set))]
    pub fn set_alternate_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.attributedAlternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedAlternateTitle"))]
    pub fn attributed_alternate_title(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.attributedAlternateTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedAlternateTitle", set)
    )]
    pub fn set_attributed_alternate_title(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.hasDestructiveAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasDestructiveAction"))]
    pub fn has_destructive_action(&self) -> bool {
        match self.absent {}
    }
}

impl NsButton {
    /// Sets `AppKit.NSButton.hasDestructiveAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasDestructiveAction", set))]
    pub fn set_has_destructive_action(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.sound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sound"))]
    pub fn sound(&self) -> Option<NsSound> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.sound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sound", set))]
    pub fn set_sound(&self, value: Option<&NsSound>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.maxAcceleratorLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxAcceleratorLevel"))]
    pub fn max_accelerator_level(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.maxAcceleratorLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxAcceleratorLevel", set))]
    pub fn set_max_accelerator_level(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.setPeriodicDelay(_:interval:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setPeriodicDelay(_:interval:)")
    )]
    pub fn set_periodic_delay(&self, delay: f32, interval: f32) {
        let _ = (delay, interval);
        match self.absent {}
    }

    /// `AppKit.NSButton.bezelStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelStyle"))]
    pub fn bezel_style(&self) -> NsButtonBezelStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.bezelStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelStyle", set))]
    pub fn set_bezel_style(&self, value: NsButtonBezelStyle) {
        let _ = value;
        match self.absent {}
    }
}
