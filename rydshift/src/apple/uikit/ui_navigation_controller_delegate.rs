// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UINavigationControllerDelegate`, which a type conforms to through an adapter: `AnyUiNavigationControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UINavigationControllerDelegate")
)]
pub trait UiNavigationControllerDelegate: Sized + 'static {
    /// `UIKit.UINavigationControllerDelegate.navigationController(_:animationControllerFor:from:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "navigationController(_:animationControllerFor:from:to:)"
        )
    )]
    fn navigation_controller_animation_controller_for_from_to(
        &self,
        main: MainThread,
        navigation_controller: UiNavigationController,
        operation: UiNavigationControllerOperation,
        from_vc: UiViewController,
        to_vc: UiViewController,
    ) -> Option<AnyUiViewControllerAnimatedTransitioning> {
        let _ = (navigation_controller, operation, from_vc, to_vc);
        main.never()
    }

    /// `UIKit.UINavigationControllerDelegate.navigationController(_:didShow:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "navigationController(_:didShow:animated:)")
    )]
    fn navigation_controller_did_show_animated(
        &self,
        main: MainThread,
        navigation_controller: UiNavigationController,
        view_controller: UiViewController,
        animated: bool,
    ) {
        let _ = (navigation_controller, view_controller, animated);
        main.never()
    }

    /// `UIKit.UINavigationControllerDelegate.navigationController(_:interactionControllerFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "navigationController(_:interactionControllerFor:)")
    )]
    fn navigation_controller_interaction_controller_for(
        &self,
        main: MainThread,
        navigation_controller: UiNavigationController,
        animation_controller: AnyUiViewControllerAnimatedTransitioning,
    ) -> Option<AnyUiViewControllerInteractiveTransitioning> {
        let _ = (navigation_controller, animation_controller);
        main.never()
    }

    /// `UIKit.UINavigationControllerDelegate.navigationControllerPreferredInterfaceOrientationForPresentation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "navigationControllerPreferredInterfaceOrientationForPresentation(_:)"
        )
    )]
    fn navigation_controller_preferred_interface_orientation_for_presentation(
        &self,
        main: MainThread,
        navigation_controller: UiNavigationController,
    ) -> UiInterfaceOrientation {
        let _ = navigation_controller;
        main.never()
    }

    /// `UIKit.UINavigationControllerDelegate.navigationControllerSupportedInterfaceOrientations(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "navigationControllerSupportedInterfaceOrientations(_:)"
        )
    )]
    fn navigation_controller_supported_interface_orientations(
        &self,
        main: MainThread,
        navigation_controller: UiNavigationController,
    ) -> UiInterfaceOrientationMask {
        let _ = navigation_controller;
        main.never()
    }

    /// `UIKit.UINavigationControllerDelegate.navigationController(_:willShow:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "navigationController(_:willShow:animated:)")
    )]
    fn navigation_controller_will_show_animated(
        &self,
        main: MainThread,
        navigation_controller: UiNavigationController,
        view_controller: UiViewController,
        animated: bool,
    ) {
        let _ = (navigation_controller, view_controller, animated);
        main.never()
    }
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
