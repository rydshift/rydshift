// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTab {
    /// `UIKit.UITab.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UITab.isEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isEnabled", available = "iOS 18.4, macCatalyst 18.4")
    )]
    pub fn is_enabled(&self, since: SinceIos18_4Catalyst18_4) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UITab.isEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isEnabled",
            set,
            available = "iOS 18.4, macCatalyst 18.4"
        )
    )]
    pub fn set_is_enabled(&self, since: SinceIos18_4Catalyst18_4, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UITab.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle"))]
    pub fn subtitle(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle", set))]
    pub fn set_subtitle(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.badgeValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeValue"))]
    pub fn badge_value(&self) -> Option<String> {
        match self.absent {}
    }
}

impl UiTab {
    /// Sets `UIKit.UITab.badgeValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeValue", set))]
    pub fn set_badge_value(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.preferredPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredPlacement"))]
    pub fn preferred_placement(&self) -> UiTabPlacement {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.preferredPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredPlacement", set))]
    pub fn set_preferred_placement(&self, value: UiTabPlacement) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<UiTabGroup> {
        match self.absent {}
    }

    /// `UIKit.UITab.tabBarController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabBarController"))]
    pub fn tab_bar_controller(&self) -> Option<UiTabBarController> {
        match self.absent {}
    }

    /// `UIKit.UITab.viewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewController"))]
    pub fn view_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UITab.managingTabGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "managingTabGroup"))]
    pub fn managing_tab_group(&self) -> Option<UiTabGroup> {
        match self.absent {}
    }

    /// `UIKit.UITab.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.isHiddenByDefault`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHiddenByDefault"))]
    pub fn is_hidden_by_default(&self) -> bool {
        match self.absent {}
    }
}

impl UiTab {
    /// Sets `UIKit.UITab.isHiddenByDefault`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHiddenByDefault", set))]
    pub fn set_is_hidden_by_default(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.allowsHiding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsHiding"))]
    pub fn allows_hiding(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.allowsHiding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsHiding", set))]
    pub fn set_allows_hiding(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.hasVisiblePlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVisiblePlacement"))]
    pub fn has_visible_placement(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITab.accessibilityIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityIdentifier"))]
    pub fn accessibility_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.accessibilityIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIdentifier", set)
    )]
    pub fn set_accessibility_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.frame(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frame(in:)"))]
    pub fn frame(&self, reference_view: &UiView) -> Option<CgRect> {
        let _ = reference_view;
        match self.absent {}
    }

    /// `UIKit.UITab.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
