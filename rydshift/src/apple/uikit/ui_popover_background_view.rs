// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    pub fn set_arrow_direction(&self, value: UiPopoverArrowDirection) {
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

    /// `UIKit.UIPopoverBackgroundView.arrowBase()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "arrowBase()"))]
    pub fn arrow_base(main: MainThread) -> f64 {
        main.never()
    }

    /// `UIKit.UIPopoverBackgroundView.contentViewInsets()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "contentViewInsets()"))]
    pub fn content_view_insets(main: MainThread) -> UiEdgeInsets {
        main.never()
    }

    /// `UIKit.UIPopoverBackgroundView.arrowHeight()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "arrowHeight()"))]
    pub fn arrow_height(main: MainThread) -> f64 {
        main.never()
    }
}

/// `any UIKit.UIPopoverBackgroundViewMethods`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPopoverBackgroundViewMethods")
)]
pub struct AnyUiPopoverBackgroundViewMethods {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiPopoverBackgroundViewMethods {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiPopoverBackgroundViewMethods {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPopoverBackgroundViewMethods) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIPopoverControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPopoverControllerDelegate", main_actor)
)]
pub struct AnyUiPopoverControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPopoverControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPopoverControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPopoverControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPopoverControllerDelegate {
    /// An object that conforms to `UIKit.UIPopoverControllerDelegate` by `value`'s impl of `UiPopoverControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPopoverControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiPopoverControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPopoverControllerDelegate`, which a type conforms to through an adapter: `AnyUiPopoverControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPopoverControllerDelegate")
)]
pub trait UiPopoverControllerDelegate: Sized + 'static {}
