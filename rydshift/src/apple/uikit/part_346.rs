// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSplitViewController {
    /// `UIKit.UISplitViewController.splitBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "splitBehavior"))]
    pub fn split_behavior(&self) -> UiSplitViewControllerSplitBehavior {
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.setViewController(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setViewController(_:for:)"))]
    pub fn set_view_controller(
        &self,
        vc: Option<&UiViewController>,
        column: UiSplitViewControllerColumn,
    ) {
        let _ = (vc, column);
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.viewController(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewController(for:)"))]
    pub fn view_controller(&self, column: UiSplitViewControllerColumn) -> Option<UiViewController> {
        let _ = column;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.hide(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hide(_:)"))]
    pub fn hide(&self, column: UiSplitViewControllerColumn) {
        let _ = column;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.show(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "show(_:)"))]
    pub fn show(&self, column: UiSplitViewControllerColumn) {
        let _ = column;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.isShowing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isShowing(_:)", available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn is_showing(
        &self,
        since: SinceIos26_0Catalyst26_0,
        column: UiSplitViewControllerColumn,
    ) -> bool {
        let _ = (since, column);
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.viewControllers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewControllers"))]
    pub fn view_controllers(&self) -> Vec<UiViewController> {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.viewControllers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewControllers", set))]
    pub fn set_view_controllers(&self, value: &[&UiViewController]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.presentsWithGesture`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentsWithGesture"))]
    pub fn presents_with_gesture(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.presentsWithGesture`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentsWithGesture", set))]
    pub fn set_presents_with_gesture(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiSplitViewController {
    /// `UIKit.UISplitViewController.isCollapsed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCollapsed"))]
    pub fn is_collapsed(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.preferredDisplayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredDisplayMode"))]
    pub fn preferred_display_mode(&self) -> UiSplitViewControllerDisplayMode {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.preferredDisplayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredDisplayMode", set))]
    pub fn set_preferred_display_mode(&self, value: UiSplitViewControllerDisplayMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.displayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayMode"))]
    pub fn display_mode(&self) -> UiSplitViewControllerDisplayMode {
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.displayModeButtonItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayModeButtonItem"))]
    pub fn display_mode_button_item(&self) -> UiBarButtonItem {
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.displayModeButtonVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "displayModeButtonVisibility")
    )]
    pub fn display_mode_button_visibility(
        &self,
    ) -> UiSplitViewControllerDisplayModeButtonVisibility {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.displayModeButtonVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "displayModeButtonVisibility", set)
    )]
    pub fn set_display_mode_button_visibility(
        &self,
        value: UiSplitViewControllerDisplayModeButtonVisibility,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.preferredPrimaryColumnWidthFraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredPrimaryColumnWidthFraction")
    )]
    pub fn preferred_primary_column_width_fraction(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.preferredPrimaryColumnWidthFraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredPrimaryColumnWidthFraction", set)
    )]
    pub fn set_preferred_primary_column_width_fraction(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.preferredPrimaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredPrimaryColumnWidth")
    )]
    pub fn preferred_primary_column_width(&self) -> f64 {
        match self.absent {}
    }
}
