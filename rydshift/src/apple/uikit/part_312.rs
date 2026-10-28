// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTabBarItemStateAppearance {
    /// `UIKit.UITabBarItemStateAppearance.titlePositionAdjustment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titlePositionAdjustment"))]
    pub fn title_position_adjustment(&self) -> UiOffset {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarItemStateAppearance.titlePositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlePositionAdjustment", set)
    )]
    pub fn set_title_position_adjustment(&self, value: &UiOffset) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarItemStateAppearance.iconColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "iconColor"))]
    pub fn icon_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarItemStateAppearance.iconColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "iconColor", set))]
    pub fn set_icon_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarItemStateAppearance.badgePositionAdjustment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgePositionAdjustment"))]
    pub fn badge_position_adjustment(&self) -> UiOffset {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarItemStateAppearance.badgePositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "badgePositionAdjustment", set)
    )]
    pub fn set_badge_position_adjustment(&self, value: &UiOffset) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarItemStateAppearance.badgeBackgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeBackgroundColor"))]
    pub fn badge_background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarItemStateAppearance.badgeBackgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeBackgroundColor", set))]
    pub fn set_badge_background_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarItemStateAppearance.badgeTitlePositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "badgeTitlePositionAdjustment")
    )]
    pub fn badge_title_position_adjustment(&self) -> UiOffset {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarItemStateAppearance.badgeTitlePositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "badgeTitlePositionAdjustment", set)
    )]
    pub fn set_badge_title_position_adjustment(&self, value: &UiOffset) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UITabBarItem.SystemItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITabBarItem.SystemItem")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTabBarItemSystemItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "more"))]
    More,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "favorites"))]
    Favorites,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "featured"))]
    Featured,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topRated"))]
    TopRated,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "recents"))]
    Recents,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "contacts"))]
    Contacts,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "history"))]
    History,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bookmarks"))]
    Bookmarks,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "search"))]
    Search,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "downloads"))]
    Downloads,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "mostRecent"))]
    MostRecent,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "mostViewed"))]
    MostViewed,
}

/// `UIKit.UITabGroup`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITabGroup", main_actor))]
pub struct UiTabGroup {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabGroup {
    /// The value as a `UIKit.UITab`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_tab(&self) -> UiTab {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITabGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTabGroup {
    /// `UIKit.UITabGroup.selectedChild`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedChild"))]
    pub fn selected_child(&self) -> Option<UiTab> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.selectedChild`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedChild", set))]
    pub fn set_selected_child(&self, value: Option<&UiTab>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabGroup.defaultChildIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultChildIdentifier"))]
    pub fn default_child_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.defaultChildIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "defaultChildIdentifier", set)
    )]
    pub fn set_default_child_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabGroup.children`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "children"))]
    pub fn children(&self) -> Vec<UiTab> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.children`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "children", set))]
    pub fn set_children(&self, value: &[&UiTab]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabGroup.displayOrderIdentifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayOrderIdentifiers"))]
    pub fn display_order_identifiers(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.displayOrderIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "displayOrderIdentifiers", set)
    )]
    pub fn set_display_order_identifiers(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabGroup.allowsReordering`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsReordering"))]
    pub fn allows_reordering(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.allowsReordering`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsReordering", set))]
    pub fn set_allows_reordering(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
