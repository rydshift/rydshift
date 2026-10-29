// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISnapBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISnapBehavior", main_actor)
)]
pub struct UiSnapBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSnapBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSnapBehavior {
    /// The value as a `UIKit.UIDynamicBehavior`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_dynamic_behavior(&self) -> UiDynamicBehavior {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISnapBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSnapBehavior> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSnapBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSnapBehavior {
    /// `UIKit.UISnapBehavior.init(item:snapTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(item:snapTo:)"))]
    pub fn with_item_snap_to(
        main: MainThread,
        item: &AnyUiDynamicItem,
        point: CgPoint,
    ) -> UiSnapBehavior {
        let _ = (item, point);
        main.never()
    }

    /// `UIKit.UISnapBehavior.snapPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "snapPoint"))]
    pub fn snap_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UISnapBehavior.snapPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "snapPoint", set))]
    pub fn set_snap_point(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISnapBehavior.damping`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "damping"))]
    pub fn damping(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UISnapBehavior.damping`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "damping", set))]
    pub fn set_damping(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISnapBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSnapBehavior {
        main.never()
    }
}

/// `UIKit.UISplitViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISplitViewController", main_actor)
)]
pub struct UiSplitViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSplitViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSplitViewController {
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

    /// The value, where `object` is a `UIKit.UISplitViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSplitViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSplitViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSplitViewController {
    /// `UIKit.UISplitViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSplitViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISplitViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiSplitViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UISplitViewController.init(style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:)"))]
    pub fn with_style(
        main: MainThread,
        style: UiSplitViewControllerStyle,
    ) -> UiSplitViewController {
        let _ = style;
        main.never()
    }

    /// `UIKit.UISplitViewController.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> UiSplitViewControllerStyle {
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiSplitViewControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiSplitViewControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.showsSecondaryOnlyButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsSecondaryOnlyButton"))]
    pub fn shows_secondary_only_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.showsSecondaryOnlyButton`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsSecondaryOnlyButton", set)
    )]
    pub fn set_shows_secondary_only_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.preferredSplitBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredSplitBehavior"))]
    pub fn preferred_split_behavior(&self) -> UiSplitViewControllerSplitBehavior {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.preferredSplitBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSplitBehavior", set)
    )]
    pub fn set_preferred_split_behavior(&self, value: UiSplitViewControllerSplitBehavior) {
        let _ = value;
        match self.absent {}
    }
}
