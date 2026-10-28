// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIPopoverPresentationController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPopoverPresentationController", main_actor)
)]
pub struct UiPopoverPresentationController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPopoverPresentationController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPopoverPresentationController {
    /// The value as a `UIKit.UIPresentationController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_presentation_controller(&self) -> UiPresentationController {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPopoverPresentationController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPopoverPresentationController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPopoverPresentationController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPopoverPresentationController {
    /// `UIKit.UIPopoverPresentationController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPopoverPresentationControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPopoverPresentationControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.permittedArrowDirections`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "permittedArrowDirections"))]
    pub fn permitted_arrow_directions(&self) -> UiPopoverArrowDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.permittedArrowDirections`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "permittedArrowDirections", set)
    )]
    pub fn set_permitted_arrow_directions(&self, value: UiPopoverArrowDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.sourceView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceView"))]
    pub fn source_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.sourceView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceView", set))]
    pub fn set_source_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.sourceRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceRect"))]
    pub fn source_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.sourceRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceRect", set))]
    pub fn set_source_rect(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.canOverlapSourceViewRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canOverlapSourceViewRect"))]
    pub fn can_overlap_source_view_rect(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.canOverlapSourceViewRect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canOverlapSourceViewRect", set)
    )]
    pub fn set_can_overlap_source_view_rect(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
