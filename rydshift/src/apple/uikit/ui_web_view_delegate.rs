// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIWebViewDelegate`, which a type conforms to through an adapter: `AnyUiWebViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UIWebViewDelegate"))]
pub trait UiWebViewDelegate: Sized + 'static {}

/// `UIKit.UIWindow`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIWindow", main_actor))]
pub struct UiWindow {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindow {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindow {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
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

    /// The value, where `object` is a `UIKit.UIWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindow> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindow) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiWindow {
    /// `UIKit.UIWindow.init(windowScene:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(windowScene:)"))]
    pub fn with_window_scene(main: MainThread, window_scene: &UiWindowScene) -> UiWindow {
        let _ = window_scene;
        main.never()
    }

    /// `UIKit.UIWindow.windowScene`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowScene"))]
    pub fn window_scene(&self) -> Option<UiWindowScene> {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindow.windowScene`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowScene", set))]
    pub fn set_window_scene(&self, value: Option<&UiWindowScene>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindow.canResizeToFitContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canResizeToFitContent"))]
    pub fn can_resize_to_fit_content(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindow.canResizeToFitContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canResizeToFitContent", set)
    )]
    pub fn set_can_resize_to_fit_content(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindow.screen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "screen"))]
    pub fn screen(&self) -> UiScreen {
        match self.absent {}
    }

    /// `UIKit.UIWindow.windowLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowLevel"))]
    pub fn window_level(&self) -> UiWindowLevel {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindow.windowLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowLevel", set))]
    pub fn set_window_level(&self, value: &UiWindowLevel) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindow.isKeyWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isKeyWindow"))]
    pub fn is_key_window(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIWindow.canBecomeKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canBecomeKey"))]
    pub fn can_become_key(&self) -> bool {
        match self.absent {}
    }
}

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
