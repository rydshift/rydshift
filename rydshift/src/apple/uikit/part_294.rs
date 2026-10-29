// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPointerRegionRequest {
    /// `UIKit.UIPointerRegionRequest.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UIPointerRegionRequest.modifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifiers"))]
    pub fn modifiers(&self) -> UiKeyModifierFlags {
        match self.absent {}
    }

    /// `UIKit.UIPointerRegionRequest.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPointerRegionRequest {
        main.never()
    }
}

/// `UIKit.UIPointerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPointerStyle", main_actor)
)]
pub struct UiPointerStyle {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPointerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPointerStyle {
    /// The value as a `UIKit.UIHoverStyle`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_hover_style(&self) -> UiHoverStyle {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPointerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPointerStyle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPointerStyle) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPointerStyle {
    /// `UIKit.UIPointerStyle.accessories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessories"))]
    pub fn accessories(&self) -> Vec<UiPointerAccessory> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPointerStyle.accessories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessories", set))]
    pub fn set_accessories(&self, value: &[&UiPointerAccessory]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPointerStyle.hidden()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "hidden()"))]
    pub fn hidden(main: MainThread) -> UiPointerStyle {
        main.never()
    }

    /// `UIKit.UIPointerStyle.system()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "system()"))]
    pub fn system(main: MainThread) -> UiPointerStyle {
        main.never()
    }

    /// `UIKit.UIPointerStyle.init(shape:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(shape:)"))]
    pub fn with_shape(main: MainThread, shape: Option<&UiShape>) -> UiPointerStyle {
        let _ = shape;
        main.never()
    }

    /// `UIKit.UIPointerStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPointerStyle {
        main.never()
    }
}

/// `UIKit.UIPopoverArrowDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIPopoverArrowDirection", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPopoverArrowDirection(pub usize);

impl std::ops::BitOr for UiPopoverArrowDirection {
    type Output = UiPopoverArrowDirection;

    fn bitor(self, other: UiPopoverArrowDirection) -> UiPopoverArrowDirection {
        UiPopoverArrowDirection(self.0 | other.0)
    }
}

impl UiPopoverArrowDirection {
    /// `UIKit.UIPopoverArrowDirection.up`.
    pub const UP: UiPopoverArrowDirection = UiPopoverArrowDirection(1);

    /// `UIKit.UIPopoverArrowDirection.down`.
    pub const DOWN: UiPopoverArrowDirection = UiPopoverArrowDirection(2);

    /// `UIKit.UIPopoverArrowDirection.left`.
    pub const LEFT: UiPopoverArrowDirection = UiPopoverArrowDirection(4);

    /// `UIKit.UIPopoverArrowDirection.right`.
    pub const RIGHT: UiPopoverArrowDirection = UiPopoverArrowDirection(8);

    /// `UIKit.UIPopoverArrowDirection.any`.
    pub const ANY: UiPopoverArrowDirection = UiPopoverArrowDirection(15);

    /// `UIKit.UIPopoverArrowDirection.unknown`.
    pub const UNKNOWN: UiPopoverArrowDirection = UiPopoverArrowDirection(18446744073709551615);
}

/// `UIKit.UIPopoverBackgroundView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPopoverBackgroundView", main_actor)
)]
pub struct UiPopoverBackgroundView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPopoverBackgroundView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPopoverBackgroundView {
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

    /// The value, where `object` is a `UIKit.UIPopoverBackgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPopoverBackgroundView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPopoverBackgroundView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
