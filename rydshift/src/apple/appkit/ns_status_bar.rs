// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSStatusBar`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSStatusBar"))]
pub struct NsStatusBar {
    pub(crate) absent: Absent,
}

impl Clone for NsStatusBar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsStatusBar {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSStatusBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStatusBar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStatusBar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStatusBar {
    /// `AppKit.NSStatusBar.system`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "system"))]
    pub fn system(platform: Platform) -> NsStatusBar {
        platform.never()
    }

    /// `AppKit.NSStatusBar.statusItem(withLength:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "statusItem(withLength:)"))]
    pub fn status_item(&self, length: f64) -> NsStatusItem {
        let _ = length;
        match self.absent {}
    }

    /// `AppKit.NSStatusBar.removeStatusItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeStatusItem(_:)"))]
    pub fn remove_status_item(&self, item: &NsStatusItem) {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSStatusBar.isVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVertical"))]
    pub fn is_vertical(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSStatusBar.thickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "thickness"))]
    pub fn thickness(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSStatusBar.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsStatusBar {
        platform.never()
    }
}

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
