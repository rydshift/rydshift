// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSplitViewController {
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
}

impl UiSplitViewController {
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

    /// Sets `UIKit.UISplitViewController.preferredPrimaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredPrimaryColumnWidth", set)
    )]
    pub fn set_preferred_primary_column_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.minimumPrimaryColumnWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumPrimaryColumnWidth"))]
    pub fn minimum_primary_column_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.minimumPrimaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumPrimaryColumnWidth", set)
    )]
    pub fn set_minimum_primary_column_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.maximumPrimaryColumnWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumPrimaryColumnWidth"))]
    pub fn maximum_primary_column_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.maximumPrimaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumPrimaryColumnWidth", set)
    )]
    pub fn set_maximum_primary_column_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.primaryColumnWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryColumnWidth"))]
    pub fn primary_column_width(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.preferredSupplementaryColumnWidthFraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSupplementaryColumnWidthFraction")
    )]
    pub fn preferred_supplementary_column_width_fraction(&self) -> f64 {
        match self.absent {}
    }
}
