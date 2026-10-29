// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSplitViewItem {
    /// `AppKit.NSSplitViewItem.init(viewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(viewController:)"))]
    pub fn with_view_controller(
        platform: Platform,
        view_controller: &NsViewController,
    ) -> NsSplitViewItem {
        let _ = view_controller;
        platform.never()
    }

    /// `AppKit.NSSplitViewItem.init(sidebarWithViewController:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(sidebarWithViewController:)")
    )]
    pub fn with_sidebar_with_view_controller(
        platform: Platform,
        view_controller: &NsViewController,
    ) -> NsSplitViewItem {
        let _ = view_controller;
        platform.never()
    }

    /// `AppKit.NSSplitViewItem.init(contentListWithViewController:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentListWithViewController:)")
    )]
    pub fn with_content_list_with_view_controller(
        platform: Platform,
        view_controller: &NsViewController,
    ) -> NsSplitViewItem {
        let _ = view_controller;
        platform.never()
    }

    /// `AppKit.NSSplitViewItem.init(inspectorWithViewController:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(inspectorWithViewController:)")
    )]
    pub fn with_inspector_with_view_controller(
        platform: Platform,
        view_controller: &NsViewController,
    ) -> NsSplitViewItem {
        let _ = view_controller;
        platform.never()
    }

    /// `AppKit.NSSplitViewItem.behavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behavior"))]
    pub fn behavior(&self) -> NsSplitViewItemBehavior {
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.viewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewController"))]
    pub fn view_controller(&self) -> NsViewController {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.viewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewController", set))]
    pub fn set_view_controller(&self, value: &NsViewController) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.isCollapsed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCollapsed"))]
    pub fn is_collapsed(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.isCollapsed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCollapsed", set))]
    pub fn set_is_collapsed(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.canCollapse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canCollapse"))]
    pub fn can_collapse(&self) -> bool {
        match self.absent {}
    }
}

impl NsSplitViewItem {
    /// Sets `AppKit.NSSplitViewItem.canCollapse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canCollapse", set))]
    pub fn set_can_collapse(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.collapseBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collapseBehavior"))]
    pub fn collapse_behavior(&self) -> NsSplitViewItemCollapseBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.collapseBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collapseBehavior", set))]
    pub fn set_collapse_behavior(&self, value: NsSplitViewItemCollapseBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.minimumThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumThickness"))]
    pub fn minimum_thickness(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.minimumThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumThickness", set))]
    pub fn set_minimum_thickness(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.maximumThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumThickness"))]
    pub fn maximum_thickness(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.maximumThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumThickness", set))]
    pub fn set_maximum_thickness(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.preferredThicknessFraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredThicknessFraction")
    )]
    pub fn preferred_thickness_fraction(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.preferredThicknessFraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredThicknessFraction", set)
    )]
    pub fn set_preferred_thickness_fraction(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.holdingPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "holdingPriority"))]
    pub fn holding_priority(&self) -> NsLayoutConstraintPriority {
        match self.absent {}
    }
}

impl NsSplitViewItem {
    /// Sets `AppKit.NSSplitViewItem.holdingPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "holdingPriority", set))]
    pub fn set_holding_priority(&self, value: &NsLayoutConstraintPriority) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.automaticMaximumThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "automaticMaximumThickness"))]
    pub fn automatic_maximum_thickness(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.automaticMaximumThickness`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticMaximumThickness", set)
    )]
    pub fn set_automatic_maximum_thickness(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.canCollapseFromWindowResize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canCollapseFromWindowResize")
    )]
    pub fn can_collapse_from_window_resize(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.canCollapseFromWindowResize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canCollapseFromWindowResize", set)
    )]
    pub fn set_can_collapse_from_window_resize(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.allowsFullHeightLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFullHeightLayout"))]
    pub fn allows_full_height_layout(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.allowsFullHeightLayout`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsFullHeightLayout", set)
    )]
    pub fn set_allows_full_height_layout(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.titlebarSeparatorStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titlebarSeparatorStyle"))]
    pub fn titlebar_separator_style(&self) -> NsTitlebarSeparatorStyle {
        match self.absent {}
    }
}
