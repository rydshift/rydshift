// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIStepper`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIStepper", main_actor))]
pub struct UiStepper {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiStepper {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiStepper {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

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

    /// The value, where `object` is a `UIKit.UIStepper`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiStepper> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiStepper) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiStepper {
    /// `UIKit.UIStepper.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous"))]
    pub fn is_continuous(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIStepper.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous", set))]
    pub fn set_is_continuous(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStepper.autorepeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autorepeat"))]
    pub fn autorepeat(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIStepper.autorepeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autorepeat", set))]
    pub fn set_autorepeat(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStepper.wraps`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wraps"))]
    pub fn wraps(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIStepper.wraps`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wraps", set))]
    pub fn set_wraps(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStepper.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIStepper.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value", set))]
    pub fn set_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStepper.minimumValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumValue"))]
    pub fn minimum_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIStepper.minimumValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumValue", set))]
    pub fn set_minimum_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
