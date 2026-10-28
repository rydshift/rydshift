// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UINavigationControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UINavigationControllerDelegate", main_actor)
)]
pub struct AnyUiNavigationControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiNavigationControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiNavigationControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiNavigationControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiNavigationControllerDelegate {
    /// An object that conforms to `UIKit.UINavigationControllerDelegate` by `value`'s impl of `UiNavigationControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiNavigationControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiNavigationControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UINavigationControllerDelegate`, which a type conforms to through an adapter: `AnyUiNavigationControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UINavigationControllerDelegate")
)]
pub trait UiNavigationControllerDelegate: Sized + 'static {
    optional_requirement!("navigationController(_:animationControllerFor:from:to:)" fn navigation_controller_animation_controller_for_from_to(&self, main: MainThread, navigation_controller: UiNavigationController, operation: UiNavigationControllerOperation, from_vc: UiViewController, to_vc: UiViewController) -> Option<AnyUiViewControllerAnimatedTransitioning>);
    optional_requirement!("navigationController(_:didShow:animated:)" fn navigation_controller_did_show_animated(&self, main: MainThread, navigation_controller: UiNavigationController, view_controller: UiViewController, animated: bool));
    optional_requirement!("navigationController(_:interactionControllerFor:)" fn navigation_controller_interaction_controller_for(&self, main: MainThread, navigation_controller: UiNavigationController, animation_controller: AnyUiViewControllerAnimatedTransitioning) -> Option<AnyUiViewControllerInteractiveTransitioning>);
    optional_requirement!("navigationControllerPreferredInterfaceOrientationForPresentation(_:)" fn navigation_controller_preferred_interface_orientation_for_presentation(&self, main: MainThread, navigation_controller: UiNavigationController) -> UiInterfaceOrientation);
    optional_requirement!("navigationControllerSupportedInterfaceOrientations(_:)" fn navigation_controller_supported_interface_orientations(&self, main: MainThread, navigation_controller: UiNavigationController) -> UiInterfaceOrientationMask);
    optional_requirement!("navigationController(_:willShow:animated:)" fn navigation_controller_will_show_animated(&self, main: MainThread, navigation_controller: UiNavigationController, view_controller: UiViewController, animated: bool));
}

/// `UIKit.UINavigationController.Operation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UINavigationController.Operation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiNavigationControllerOperation(pub isize);

impl UiNavigationControllerOperation {
    /// `UIKit.UINavigationController.Operation.none`.
    pub const NONE: UiNavigationControllerOperation = UiNavigationControllerOperation(0);

    /// `UIKit.UINavigationController.Operation.push`.
    pub const PUSH: UiNavigationControllerOperation = UiNavigationControllerOperation(1);

    /// `UIKit.UINavigationController.Operation.pop`.
    pub const POP: UiNavigationControllerOperation = UiNavigationControllerOperation(2);
}

/// `UIKit.UINavigationItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UINavigationItem", main_actor)
)]
pub struct UiNavigationItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiNavigationItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiNavigationItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UINavigationItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiNavigationItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiNavigationItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
