// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSStatusBarButton`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSStatusBarButton", main_actor)
)]
pub struct NsStatusBarButton {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsStatusBarButton {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsStatusBarButton {
    /// The value as a `AppKit.NSButton`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_button(&self) -> NsButton {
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

    /// The value, where `object` is a `AppKit.NSStatusBarButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStatusBarButton> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStatusBarButton) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStatusBarButton {
    /// `AppKit.NSStatusBarButton.appearsDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearsDisabled"))]
    pub fn appears_disabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSStatusBarButton.appearsDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearsDisabled", set))]
    pub fn set_appears_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStatusBarButton.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsStatusBarButton {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSStatusBarButton.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsStatusBarButton> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSStatusBarButton.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsStatusBarButton {
        main.never()
    }
}

/// `AppKit.NSStatusItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSStatusItem"))]
pub struct NsStatusItem {
    pub(crate) absent: Absent,
}

impl Clone for NsStatusItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsStatusItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSStatusItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStatusItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStatusItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStatusItem {
    /// `AppKit.NSStatusItem.variableLength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "variableLength"))]
    pub fn variable_length(platform: Platform) -> f64 {
        platform.never()
    }

    /// `AppKit.NSStatusItem.squareLength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "squareLength"))]
    pub fn square_length(platform: Platform) -> f64 {
        platform.never()
    }

    /// `AppKit.NSStatusItem.statusBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "statusBar"))]
    pub fn status_bar(&self) -> Option<NsStatusBar> {
        match self.absent {}
    }

    /// `AppKit.NSStatusItem.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStatusItem.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length", set))]
    pub fn set_length(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStatusItem.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> Option<NsMenu> {
        match self.absent {}
    }

    /// Sets `AppKit.NSStatusItem.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStatusItem.button`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "button"))]
    pub fn button(&self) -> Option<NsStatusBarButton> {
        match self.absent {}
    }

    /// `AppKit.NSStatusItem.behavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behavior"))]
    pub fn behavior(&self) -> NsStatusItemBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSStatusItem.behavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behavior", set))]
    pub fn set_behavior(&self, value: NsStatusItemBehavior) {
        let _ = value;
        match self.absent {}
    }
}
