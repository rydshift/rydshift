// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiPopoverBackgroundView {
    /// `UIKit.UIPopoverBackgroundView.arrowOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrowOffset"))]
    pub fn arrow_offset(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverBackgroundView.arrowOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrowOffset", set))]
    pub fn set_arrow_offset(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverBackgroundView.arrowDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrowDirection"))]
    pub fn arrow_direction(&self) -> UiPopoverArrowDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverBackgroundView.arrowDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrowDirection", set))]
    pub fn set_arrow_direction(&self, value: &UiPopoverArrowDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverBackgroundView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiPopoverBackgroundView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIPopoverBackgroundView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPopoverBackgroundView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIPopoverBackgroundView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPopoverBackgroundView {
        main.never()
    }
}
