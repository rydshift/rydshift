// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl EnvironmentValues {
    /// `SwiftUICore.EnvironmentValues.openDocument`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "openDocument",
            available = "macOS 15.0",
            module = "SwiftUI"
        )
    )]
    pub fn open_document(&self) -> OpenDocumentAction {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.menuOrder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "menuOrder", module = "SwiftUI")
    )]
    pub fn menu_order(&self) -> MenuOrder {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.menuOrder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "menuOrder", set, module = "SwiftUI")
    )]
    pub fn set_menu_order(&mut self, value: &MenuOrder) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.springLoadingBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "springLoadingBehavior", module = "SwiftUI")
    )]
    pub fn spring_loading_behavior(&self) -> SpringLoadingBehavior {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.isTabBarShowingSections`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isTabBarShowingSections", module = "SwiftUI")
    )]
    pub fn is_tab_bar_showing_sections(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.tabBarPlacement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tabBarPlacement", module = "SwiftUI")
    )]
    pub fn tab_bar_placement(&self) -> Option<TabBarPlacement> {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.scenePhase`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scenePhase", module = "SwiftUI")
    )]
    pub fn scene_phase(&self) -> ScenePhase {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.scenePhase`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scenePhase", set, module = "SwiftUI")
    )]
    pub fn set_scene_phase(&mut self, value: ScenePhase) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.defaultMinListRowHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "defaultMinListRowHeight", module = "SwiftUI")
    )]
    pub fn default_min_list_row_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.defaultMinListRowHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "defaultMinListRowHeight", set, module = "SwiftUI")
    )]
    pub fn set_default_min_list_row_height(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// `SwiftUICore.EnvironmentValues.navigationLinkIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "navigationLinkIndicatorVisibility", module = "SwiftUI")
    )]
    pub fn navigation_link_indicator_visibility(&self) -> Visibility {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.refresh`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "refresh", module = "SwiftUI")
    )]
    pub fn refresh(&self) -> Option<RefreshAction> {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.sidebarRowSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sidebarRowSize", module = "SwiftUI")
    )]
    pub fn sidebar_row_size(&self) -> SidebarRowSize {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.sidebarRowSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sidebarRowSize", set, module = "SwiftUI")
    )]
    pub fn set_sidebar_row_size(&mut self, value: SidebarRowSize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.verticalScrollIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "verticalScrollIndicatorVisibility", module = "SwiftUI")
    )]
    pub fn vertical_scroll_indicator_visibility(&self) -> ScrollIndicatorVisibility {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.verticalScrollIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "verticalScrollIndicatorVisibility",
            set,
            module = "SwiftUI"
        )
    )]
    pub fn set_vertical_scroll_indicator_visibility(&mut self, value: &ScrollIndicatorVisibility) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.horizontalScrollIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "horizontalScrollIndicatorVisibility", module = "SwiftUI")
    )]
    pub fn horizontal_scroll_indicator_visibility(&self) -> ScrollIndicatorVisibility {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.horizontalScrollIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "horizontalScrollIndicatorVisibility",
            set,
            module = "SwiftUI"
        )
    )]
    pub fn set_horizontal_scroll_indicator_visibility(
        &mut self,
        value: &ScrollIndicatorVisibility,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.isScrollEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isScrollEnabled", module = "SwiftUI")
    )]
    pub fn is_scroll_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.isScrollEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isScrollEnabled", set, module = "SwiftUI")
    )]
    pub fn set_is_scroll_enabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
