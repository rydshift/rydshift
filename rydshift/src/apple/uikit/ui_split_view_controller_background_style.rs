// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISplitViewController.BackgroundStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UISplitViewController.BackgroundStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSplitViewControllerBackgroundStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sidebar"))]
    Sidebar,
}

/// `UIKit.UISplitViewController.DisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UISplitViewController.DisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSplitViewControllerDisplayMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "secondaryOnly"))]
    SecondaryOnly,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "oneBesideSecondary"))]
    OneBesideSecondary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "oneOverSecondary"))]
    OneOverSecondary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "twoBesideSecondary"))]
    TwoBesideSecondary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "twoOverSecondary"))]
    TwoOverSecondary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "twoDisplaceSecondary"))]
    TwoDisplaceSecondary,
}

/// `UIKit.UISplitViewController.DisplayModeButtonVisibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UISplitViewController.DisplayModeButtonVisibility")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSplitViewControllerDisplayModeButtonVisibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "never"))]
    Never,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "always"))]
    Always,
}

/// `UIKit.UISplitViewController.PrimaryEdge`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UISplitViewController.PrimaryEdge")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSplitViewControllerPrimaryEdge {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
}

/// `UIKit.UISplitViewController.SplitBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UISplitViewController.SplitBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSplitViewControllerSplitBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tile"))]
    Tile,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "overlay"))]
    Overlay,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "displace"))]
    Displace,
}

/// `UIKit.UISplitViewController.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UISplitViewController.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSplitViewControllerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "doubleColumn"))]
    DoubleColumn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tripleColumn"))]
    TripleColumn,
}

/// `UIKit.UISpringLoadedInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISpringLoadedInteraction", main_actor)
)]
pub struct UiSpringLoadedInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSpringLoadedInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSpringLoadedInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISpringLoadedInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSpringLoadedInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSpringLoadedInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSpringLoadedInteraction {
    /// `UIKit.UISpringLoadedInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UISpringLoadedInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UISpringLoadedInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `UIKit.UISpringLoadedInteractionEffectState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UISpringLoadedInteractionEffectState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSpringLoadedInteractionEffectState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inactive"))]
    Inactive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "possible"))]
    Possible,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "activating"))]
    Activating,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "activated"))]
    Activated,
}

/// `UIKit.UISpringTimingParameters`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISpringTimingParameters", main_actor)
)]
pub struct UiSpringTimingParameters {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSpringTimingParameters {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSpringTimingParameters {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISpringTimingParameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSpringTimingParameters> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSpringTimingParameters) -> bool {
        let _ = other;
        match self.absent {}
    }
}
