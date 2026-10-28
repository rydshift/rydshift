// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSplitViewControllerColumn {
    /// `UIKit.UISplitViewController.Column.primary`.
    pub const PRIMARY: UiSplitViewControllerColumn = UiSplitViewControllerColumn(0);

    /// `UIKit.UISplitViewController.Column.supplementary`.
    pub const SUPPLEMENTARY: UiSplitViewControllerColumn = UiSplitViewControllerColumn(1);

    /// `UIKit.UISplitViewController.Column.secondary`.
    pub const SECONDARY: UiSplitViewControllerColumn = UiSplitViewControllerColumn(2);

    /// `UIKit.UISplitViewController.Column.compact`.
    pub const COMPACT: UiSplitViewControllerColumn = UiSplitViewControllerColumn(3);

    /// `UIKit.UISplitViewController.Column.inspector`.
    pub const INSPECTOR: UiSplitViewControllerColumn = UiSplitViewControllerColumn(4);
}

/// `any UIKit.UISplitViewControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISplitViewControllerDelegate", main_actor)
)]
pub struct AnyUiSplitViewControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSplitViewControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSplitViewControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSplitViewControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiSplitViewControllerDelegate {
    /// An object that conforms to `UIKit.UISplitViewControllerDelegate` by `value`'s impl of `UiSplitViewControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiSplitViewControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiSplitViewControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UISplitViewControllerDelegate`, which a type conforms to through an adapter: `AnyUiSplitViewControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UISplitViewControllerDelegate")
)]
pub trait UiSplitViewControllerDelegate: Sized + 'static {
    optional_requirement!("primaryViewController(forCollapsing:)" fn primary_view_controller_for_collapsing(&self, main: MainThread, split_view_controller: UiSplitViewController) -> Option<UiViewController>);
    optional_requirement!("primaryViewController(forExpanding:)" fn primary_view_controller_for_expanding(&self, main: MainThread, split_view_controller: UiSplitViewController) -> Option<UiViewController>);
    optional_requirement!("splitViewController(_:collapseSecondary:onto:)" fn split_view_controller_collapse_secondary_onto(&self, main: MainThread, split_view_controller: UiSplitViewController, secondary_view_controller: UiViewController, primary_view_controller: UiViewController) -> bool);
    optional_requirement!("splitViewControllerDidCollapse(_:)" fn split_view_controller_did_collapse(&self, main: MainThread, svc: UiSplitViewController));
    optional_requirement!("splitViewControllerDidExpand(_:)" fn split_view_controller_did_expand(&self, main: MainThread, svc: UiSplitViewController));
    optional_requirement!("splitViewController(_:displayModeForExpandingToProposedDisplayMode:)" fn split_view_controller_display_mode_for_expanding_to_proposed_display_mode(&self, main: MainThread, svc: UiSplitViewController, proposed_display_mode: UiSplitViewControllerDisplayMode) -> UiSplitViewControllerDisplayMode);
    optional_requirement!("splitViewControllerInteractivePresentationGestureDidEnd(_:)" fn split_view_controller_interactive_presentation_gesture_did_end(&self, main: MainThread, svc: UiSplitViewController));
    optional_requirement!("splitViewControllerInteractivePresentationGestureWillBegin(_:)" fn split_view_controller_interactive_presentation_gesture_will_begin(&self, main: MainThread, svc: UiSplitViewController));
    optional_requirement!("splitViewControllerPreferredInterfaceOrientationForPresentation(_:)" fn split_view_controller_preferred_interface_orientation_for_presentation(&self, main: MainThread, split_view_controller: UiSplitViewController) -> UiInterfaceOrientation);
    optional_requirement!("splitViewController(_:separateSecondaryFrom:)" fn split_view_controller_separate_secondary_from(&self, main: MainThread, split_view_controller: UiSplitViewController, primary_view_controller: UiViewController) -> Option<UiViewController>);
    optional_requirement!("splitViewControllerSupportedInterfaceOrientations(_:)" fn split_view_controller_supported_interface_orientations(&self, main: MainThread, split_view_controller: UiSplitViewController) -> UiInterfaceOrientationMask);
    optional_requirement!("splitViewController(_:topColumnForCollapsingToProposedTopColumn:)" fn split_view_controller_top_column_for_collapsing_to_proposed_top_column(&self, main: MainThread, svc: UiSplitViewController, proposed_top_column: UiSplitViewControllerColumn) -> UiSplitViewControllerColumn);
    optional_requirement!("splitViewController(_:willChangeTo:)" fn split_view_controller_will_change_to(&self, main: MainThread, svc: UiSplitViewController, display_mode: UiSplitViewControllerDisplayMode));
    optional_requirement!("splitViewController(_:willHide:)" fn split_view_controller_will_hide(&self, main: MainThread, svc: UiSplitViewController, column: UiSplitViewControllerColumn));
    optional_requirement!("splitViewController(_:willShow:)" fn split_view_controller_will_show(&self, main: MainThread, svc: UiSplitViewController, column: UiSplitViewControllerColumn));
    optional_requirement!("targetDisplayModeForAction(in:)" fn target_display_mode_for_action(&self, main: MainThread, svc: UiSplitViewController) -> UiSplitViewControllerDisplayMode);
}

/// `UIKit.UISplitViewController.DisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UISplitViewController.DisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSplitViewControllerDisplayMode(pub isize);

impl UiSplitViewControllerDisplayMode {
    /// `UIKit.UISplitViewController.DisplayMode.automatic`.
    pub const AUTOMATIC: UiSplitViewControllerDisplayMode = UiSplitViewControllerDisplayMode(0);

    /// `UIKit.UISplitViewController.DisplayMode.secondaryOnly`.
    pub const SECONDARY_ONLY: UiSplitViewControllerDisplayMode =
        UiSplitViewControllerDisplayMode(1);

    /// `UIKit.UISplitViewController.DisplayMode.oneBesideSecondary`.
    pub const ONE_BESIDE_SECONDARY: UiSplitViewControllerDisplayMode =
        UiSplitViewControllerDisplayMode(2);

    /// `UIKit.UISplitViewController.DisplayMode.oneOverSecondary`.
    pub const ONE_OVER_SECONDARY: UiSplitViewControllerDisplayMode =
        UiSplitViewControllerDisplayMode(3);

    /// `UIKit.UISplitViewController.DisplayMode.twoBesideSecondary`.
    pub const TWO_BESIDE_SECONDARY: UiSplitViewControllerDisplayMode =
        UiSplitViewControllerDisplayMode(4);

    /// `UIKit.UISplitViewController.DisplayMode.twoOverSecondary`.
    pub const TWO_OVER_SECONDARY: UiSplitViewControllerDisplayMode =
        UiSplitViewControllerDisplayMode(5);

    /// `UIKit.UISplitViewController.DisplayMode.twoDisplaceSecondary`.
    pub const TWO_DISPLACE_SECONDARY: UiSplitViewControllerDisplayMode =
        UiSplitViewControllerDisplayMode(6);
}

/// `UIKit.UISplitViewController.DisplayModeButtonVisibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UISplitViewController.DisplayModeButtonVisibility")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSplitViewControllerDisplayModeButtonVisibility(pub isize);

impl UiSplitViewControllerDisplayModeButtonVisibility {
    /// `UIKit.UISplitViewController.DisplayModeButtonVisibility.automatic`.
    pub const AUTOMATIC: UiSplitViewControllerDisplayModeButtonVisibility =
        UiSplitViewControllerDisplayModeButtonVisibility(0);

    /// `UIKit.UISplitViewController.DisplayModeButtonVisibility.never`.
    pub const NEVER: UiSplitViewControllerDisplayModeButtonVisibility =
        UiSplitViewControllerDisplayModeButtonVisibility(1);

    /// `UIKit.UISplitViewController.DisplayModeButtonVisibility.always`.
    pub const ALWAYS: UiSplitViewControllerDisplayModeButtonVisibility =
        UiSplitViewControllerDisplayModeButtonVisibility(2);
}

/// `UIKit.UISplitViewController.PrimaryEdge`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UISplitViewController.PrimaryEdge")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSplitViewControllerPrimaryEdge(pub isize);

impl UiSplitViewControllerPrimaryEdge {
    /// `UIKit.UISplitViewController.PrimaryEdge.leading`.
    pub const LEADING: UiSplitViewControllerPrimaryEdge = UiSplitViewControllerPrimaryEdge(0);

    /// `UIKit.UISplitViewController.PrimaryEdge.trailing`.
    pub const TRAILING: UiSplitViewControllerPrimaryEdge = UiSplitViewControllerPrimaryEdge(1);
}
