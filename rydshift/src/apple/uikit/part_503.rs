// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// Sets `UIKit.UIWindow.screen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "screen", set))]
    pub fn set_screen(&self, value: &UiScreen) {
        let _ = value;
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
}

impl UiWindow {
    /// `UIKit.UIWindow.canBecomeKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canBecomeKey"))]
    pub fn can_become_key(&self) -> bool {
        match self.absent {}
    }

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
}

impl UiWindow {
    /// `UIKit.UIWindow.convert(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:to:)"))]
    pub fn convert_to_cg_rect(&self, rect: CgRect, window: Option<&UiWindow>) -> CgRect {
        let _ = (rect, window);
        match self.absent {}
    }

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
