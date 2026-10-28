// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPointerRegionRequest`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPointerRegionRequest", main_actor)
)]
pub struct UiPointerRegionRequest {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPointerRegionRequest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPointerRegionRequest {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPointerRegionRequest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPointerRegionRequest> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPointerRegionRequest) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
    rydshift_tool::apple(structure = "UIKit.UIPopoverArrowDirection")
)]
pub struct UiPopoverArrowDirection {
    pub(crate) absent: Absent,
}

impl Clone for UiPopoverArrowDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPopoverArrowDirection {
    /// `UIKit.UIPopoverArrowDirection.up`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "up"))]
    pub fn up(platform: Platform) -> UiPopoverArrowDirection {
        platform.never()
    }

    /// `UIKit.UIPopoverArrowDirection.down`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "down"))]
    pub fn down(platform: Platform) -> UiPopoverArrowDirection {
        platform.never()
    }

    /// `UIKit.UIPopoverArrowDirection.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "left"))]
    pub fn left(platform: Platform) -> UiPopoverArrowDirection {
        platform.never()
    }

    /// `UIKit.UIPopoverArrowDirection.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "right"))]
    pub fn right(platform: Platform) -> UiPopoverArrowDirection {
        platform.never()
    }

    /// `UIKit.UIPopoverArrowDirection.any`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "any"))]
    pub fn any(platform: Platform) -> UiPopoverArrowDirection {
        platform.never()
    }

    /// `UIKit.UIPopoverArrowDirection.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> UiPopoverArrowDirection {
        platform.never()
    }
}
