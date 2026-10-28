// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UINavigationController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UINavigationController", main_actor)
)]
pub struct UiNavigationController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiNavigationController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiNavigationController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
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

    /// The value, where `object` is a `UIKit.UINavigationController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiNavigationController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiNavigationController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiNavigationController {
    /// `UIKit.UINavigationController.init(rootViewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rootViewController:)"))]
    pub fn with_root_view_controller(
        main: MainThread,
        root_view_controller: &UiViewController,
    ) -> UiNavigationController {
        let _ = root_view_controller;
        main.never()
    }

    /// `UIKit.UINavigationController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiNavigationController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UINavigationController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, a_decoder: &NsCoder) -> Option<UiNavigationController> {
        let _ = a_decoder;
        main.never()
    }

    /// `UIKit.UINavigationController.pushViewController(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "pushViewController(_:animated:)")
    )]
    pub fn push_view_controller(&self, view_controller: &UiViewController, animated: bool) {
        let _ = (view_controller, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationController.popViewController(animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "popViewController(animated:)")
    )]
    pub fn pop_view_controller(&self, animated: bool) -> Option<UiViewController> {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UINavigationController.popToViewController(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "popToViewController(_:animated:)")
    )]
    pub fn pop_to_view_controller(
        &self,
        view_controller: &UiViewController,
        animated: bool,
    ) -> Option<Vec<UiViewController>> {
        let _ = (view_controller, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationController.popToRootViewController(animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "popToRootViewController(animated:)")
    )]
    pub fn pop_to_root_view_controller(&self, animated: bool) -> Option<Vec<UiViewController>> {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UINavigationController.topViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topViewController"))]
    pub fn top_view_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UINavigationController.visibleViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleViewController"))]
    pub fn visible_view_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UINavigationController.viewControllers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewControllers"))]
    pub fn view_controllers(&self) -> Vec<UiViewController> {
        match self.absent {}
    }
}

impl UiNavigationController {
    /// Sets `UIKit.UINavigationController.viewControllers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewControllers", set))]
    pub fn set_view_controllers(&self, value: &[&UiViewController]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationController.setViewControllers(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setViewControllers(_:animated:)")
    )]
    pub fn set_view_controllers_animated(
        &self,
        view_controllers: &[&UiViewController],
        animated: bool,
    ) {
        let _ = (view_controllers, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationController.isNavigationBarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isNavigationBarHidden"))]
    pub fn is_navigation_bar_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationController.isNavigationBarHidden`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isNavigationBarHidden", set)
    )]
    pub fn set_is_navigation_bar_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationController.setNavigationBarHidden(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNavigationBarHidden(_:animated:)")
    )]
    pub fn set_navigation_bar_hidden(&self, hidden: bool, animated: bool) {
        let _ = (hidden, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationController.navigationBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "navigationBar"))]
    pub fn navigation_bar(&self) -> UiNavigationBar {
        match self.absent {}
    }

    /// `UIKit.UINavigationController.isToolbarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isToolbarHidden"))]
    pub fn is_toolbar_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationController.isToolbarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isToolbarHidden", set))]
    pub fn set_is_toolbar_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationController.setToolbarHidden(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setToolbarHidden(_:animated:)")
    )]
    pub fn set_toolbar_hidden(&self, hidden: bool, animated: bool) {
        let _ = (hidden, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationController.toolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolbar"))]
    pub fn toolbar(&self) -> Option<UiToolbar> {
        match self.absent {}
    }
}
