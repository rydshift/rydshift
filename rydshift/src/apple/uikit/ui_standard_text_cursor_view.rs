// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIStandardTextCursorView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIStandardTextCursorView", main_actor)
)]
pub struct UiStandardTextCursorView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiStandardTextCursorView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiStandardTextCursorView {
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

    /// The value, where `object` is a `UIKit.UIStandardTextCursorView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiStandardTextCursorView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiStandardTextCursorView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiStandardTextCursorView {
    /// `UIKit.UIStandardTextCursorView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiStandardTextCursorView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIStandardTextCursorView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiStandardTextCursorView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIStandardTextCursorView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiStandardTextCursorView {
        main.never()
    }

    /// `UIKit.UIStandardTextCursorView.isBlinking`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBlinking"))]
    pub fn is_blinking(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIStandardTextCursorView.isBlinking`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBlinking", set))]
    pub fn set_is_blinking(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStandardTextCursorView.resetBlinkAnimation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resetBlinkAnimation()"))]
    pub fn reset_blink_animation(&self) {
        match self.absent {}
    }
}

/// `UIKit.UIStatusBarAnimation`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIStatusBarAnimation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiStatusBarAnimation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fade"))]
    Fade,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "slide"))]
    Slide,
}

/// `UIKit.UIStatusBarManager`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIStatusBarManager", main_actor)
)]
pub struct UiStatusBarManager {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiStatusBarManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiStatusBarManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIStatusBarManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiStatusBarManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiStatusBarManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiStatusBarManager {
    /// `UIKit.UIStatusBarManager.statusBarStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "statusBarStyle"))]
    pub fn status_bar_style(&self) -> UiStatusBarStyle {
        match self.absent {}
    }

    /// `UIKit.UIStatusBarManager.isStatusBarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isStatusBarHidden"))]
    pub fn is_status_bar_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIStatusBarManager.statusBarFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "statusBarFrame"))]
    pub fn status_bar_frame(&self) -> CgRect {
        match self.absent {}
    }
}

/// `UIKit.UIStatusBarStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIStatusBarStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiStatusBarStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lightContent"))]
    LightContent,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "darkContent"))]
    DarkContent,
}
