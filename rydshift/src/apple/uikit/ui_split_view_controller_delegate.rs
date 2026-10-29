// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISplitViewControllerDelegate`, which a type conforms to through an adapter: `AnyUiSplitViewControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UISplitViewControllerDelegate")
)]
pub trait UiSplitViewControllerDelegate: Sized + 'static {
    /// `UIKit.UISplitViewControllerDelegate.primaryViewController(forCollapsing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "primaryViewController(forCollapsing:)")
    )]
    fn primary_view_controller_for_collapsing(
        &self,
        main: MainThread,
        split_view_controller: UiSplitViewController,
    ) -> Option<UiViewController> {
        let _ = split_view_controller;
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.primaryViewController(forExpanding:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "primaryViewController(forExpanding:)")
    )]
    fn primary_view_controller_for_expanding(
        &self,
        main: MainThread,
        split_view_controller: UiSplitViewController,
    ) -> Option<UiViewController> {
        let _ = split_view_controller;
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewController(_:collapseSecondary:onto:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitViewController(_:collapseSecondary:onto:)")
    )]
    fn split_view_controller_collapse_secondary_onto(
        &self,
        main: MainThread,
        split_view_controller: UiSplitViewController,
        secondary_view_controller: UiViewController,
        primary_view_controller: UiViewController,
    ) -> bool {
        let _ = (
            split_view_controller,
            secondary_view_controller,
            primary_view_controller,
        );
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewControllerDidCollapse(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitViewControllerDidCollapse(_:)")
    )]
    fn split_view_controller_did_collapse(&self, main: MainThread, svc: UiSplitViewController) {
        let _ = svc;
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewControllerDidExpand(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitViewControllerDidExpand(_:)")
    )]
    fn split_view_controller_did_expand(&self, main: MainThread, svc: UiSplitViewController) {
        let _ = svc;
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewController(_:displayModeForExpandingToProposedDisplayMode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "splitViewController(_:displayModeForExpandingToProposedDisplayMode:)"
        )
    )]
    fn split_view_controller_display_mode_for_expanding_to_proposed_display_mode(
        &self,
        main: MainThread,
        svc: UiSplitViewController,
        proposed_display_mode: UiSplitViewControllerDisplayMode,
    ) -> UiSplitViewControllerDisplayMode {
        let _ = (svc, proposed_display_mode);
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewControllerInteractivePresentationGestureDidEnd(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "splitViewControllerInteractivePresentationGestureDidEnd(_:)"
        )
    )]
    fn split_view_controller_interactive_presentation_gesture_did_end(
        &self,
        main: MainThread,
        svc: UiSplitViewController,
    ) {
        let _ = svc;
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewControllerInteractivePresentationGestureWillBegin(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "splitViewControllerInteractivePresentationGestureWillBegin(_:)"
        )
    )]
    fn split_view_controller_interactive_presentation_gesture_will_begin(
        &self,
        main: MainThread,
        svc: UiSplitViewController,
    ) {
        let _ = svc;
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewControllerPreferredInterfaceOrientationForPresentation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "splitViewControllerPreferredInterfaceOrientationForPresentation(_:)"
        )
    )]
    fn split_view_controller_preferred_interface_orientation_for_presentation(
        &self,
        main: MainThread,
        split_view_controller: UiSplitViewController,
    ) -> UiInterfaceOrientation {
        let _ = split_view_controller;
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewController(_:separateSecondaryFrom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitViewController(_:separateSecondaryFrom:)")
    )]
    fn split_view_controller_separate_secondary_from(
        &self,
        main: MainThread,
        split_view_controller: UiSplitViewController,
        primary_view_controller: UiViewController,
    ) -> Option<UiViewController> {
        let _ = (split_view_controller, primary_view_controller);
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewControllerSupportedInterfaceOrientations(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "splitViewControllerSupportedInterfaceOrientations(_:)"
        )
    )]
    fn split_view_controller_supported_interface_orientations(
        &self,
        main: MainThread,
        split_view_controller: UiSplitViewController,
    ) -> UiInterfaceOrientationMask {
        let _ = split_view_controller;
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewController(_:topColumnForCollapsingToProposedTopColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "splitViewController(_:topColumnForCollapsingToProposedTopColumn:)"
        )
    )]
    fn split_view_controller_top_column_for_collapsing_to_proposed_top_column(
        &self,
        main: MainThread,
        svc: UiSplitViewController,
        proposed_top_column: UiSplitViewControllerColumn,
    ) -> UiSplitViewControllerColumn {
        let _ = (svc, proposed_top_column);
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewController(_:willChangeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitViewController(_:willChangeTo:)")
    )]
    fn split_view_controller_will_change_to(
        &self,
        main: MainThread,
        svc: UiSplitViewController,
        display_mode: UiSplitViewControllerDisplayMode,
    ) {
        let _ = (svc, display_mode);
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewController(_:willHide:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitViewController(_:willHide:)")
    )]
    fn split_view_controller_will_hide(
        &self,
        main: MainThread,
        svc: UiSplitViewController,
        column: UiSplitViewControllerColumn,
    ) {
        let _ = (svc, column);
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.splitViewController(_:willShow:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitViewController(_:willShow:)")
    )]
    fn split_view_controller_will_show(
        &self,
        main: MainThread,
        svc: UiSplitViewController,
        column: UiSplitViewControllerColumn,
    ) {
        let _ = (svc, column);
        main.never()
    }

    /// `UIKit.UISplitViewControllerDelegate.targetDisplayModeForAction(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "targetDisplayModeForAction(in:)")
    )]
    fn target_display_mode_for_action(
        &self,
        main: MainThread,
        svc: UiSplitViewController,
    ) -> UiSplitViewControllerDisplayMode {
        let _ = svc;
        main.never()
    }
}

/// `UIKit.UISplitViewController.DisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UISplitViewController.DisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSplitViewControllerDisplayMode(pub isize);
