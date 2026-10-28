// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiWindow {
    /// `UIKit.UIWindow.becomeKey()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "becomeKey()"))]
    pub fn become_key(&self) {
        match self.absent {}
    }

    /// `UIKit.UIWindow.resignKey()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resignKey()"))]
    pub fn resign_key(&self) {
        match self.absent {}
    }

    /// `UIKit.UIWindow.makeKey()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeKey()"))]
    pub fn make_key(&self) {
        match self.absent {}
    }

    /// `UIKit.UIWindow.makeKeyAndVisible()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeKeyAndVisible()"))]
    pub fn make_key_and_visible(&self) {
        match self.absent {}
    }

    /// `UIKit.UIWindow.rootViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rootViewController"))]
    pub fn root_view_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindow.rootViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rootViewController", set))]
    pub fn set_root_view_controller(&self, value: Option<&UiViewController>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindow.sendEvent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendEvent(_:)"))]
    pub fn send_event(&self, event: &UiEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `UIKit.UIWindow.convert(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:to:)"))]
    pub fn convert_to_cg_point(&self, point: CgPoint, window: Option<&UiWindow>) -> CgPoint {
        let _ = (point, window);
        match self.absent {}
    }

    /// `UIKit.UIWindow.convert(_:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:from:)"))]
    pub fn convert_from_cg_point(&self, point: CgPoint, window: Option<&UiWindow>) -> CgPoint {
        let _ = (point, window);
        match self.absent {}
    }

    /// `UIKit.UIWindow.convert(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:to:)"))]
    pub fn convert_to_cg_rect(&self, rect: CgRect, window: Option<&UiWindow>) -> CgRect {
        let _ = (rect, window);
        match self.absent {}
    }
}

impl UiWindow {
    /// `UIKit.UIWindow.convert(_:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:from:)"))]
    pub fn convert_from_cg_rect(&self, rect: CgRect, window: Option<&UiWindow>) -> CgRect {
        let _ = (rect, window);
        match self.absent {}
    }

    /// `UIKit.UIWindow.didBecomeVisibleNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBecomeVisibleNotification")
    )]
    pub fn did_become_visible_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIWindow.didBecomeHiddenNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBecomeHiddenNotification")
    )]
    pub fn did_become_hidden_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIWindow.didBecomeKeyNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBecomeKeyNotification")
    )]
    pub fn did_become_key_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIWindow.didResignKeyNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didResignKeyNotification")
    )]
    pub fn did_resign_key_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIWindow.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiWindow> {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UIWindow.Level`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIWindow.Level"))]
pub struct UiWindowLevel {
    pub(crate) absent: Absent,
}

impl Clone for UiWindowLevel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiWindowLevel {
    /// `UIKit.UIWindow.Level.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: f64) -> UiWindowLevel {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIWindow.Level.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: f64) -> UiWindowLevel {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIWindow.Level.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "normal", main_actor))]
    pub fn normal(main: MainThread) -> UiWindowLevel {
        main.never()
    }

    /// `UIKit.UIWindow.Level.alert`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alert", main_actor))]
    pub fn alert(main: MainThread) -> UiWindowLevel {
        main.never()
    }

    /// `UIKit.UIWindow.Level.statusBar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "statusBar", main_actor)
    )]
    pub fn status_bar(main: MainThread) -> UiWindowLevel {
        main.never()
    }
}

/// `UIKit.UIWindowScene`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowScene", main_actor)
)]
pub struct UiWindowScene {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowScene {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowScene {
    /// The value as a `UIKit.UIScene`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_scene(&self) -> UiScene {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIWindowScene`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowScene> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowScene) -> bool {
        let _ = other;
        match self.absent {}
    }
}
