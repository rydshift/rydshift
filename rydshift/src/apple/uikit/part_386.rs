// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTabBarItemPositioning {
    /// `UIKit.UITabBar.ItemPositioning.automatic`.
    pub const AUTOMATIC: UiTabBarItemPositioning = UiTabBarItemPositioning(0);

    /// `UIKit.UITabBar.ItemPositioning.fill`.
    pub const FILL: UiTabBarItemPositioning = UiTabBarItemPositioning(1);

    /// `UIKit.UITabBar.ItemPositioning.centered`.
    pub const CENTERED: UiTabBarItemPositioning = UiTabBarItemPositioning(2);
}

/// `UIKit.UITabBarItemStateAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITabBarItemStateAppearance", main_actor)
)]
pub struct UiTabBarItemStateAppearance {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabBarItemStateAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabBarItemStateAppearance {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITabBarItemStateAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabBarItemStateAppearance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabBarItemStateAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
    pub fn set_title_position_adjustment(&self, value: UiOffset) {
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
    pub fn set_badge_position_adjustment(&self, value: UiOffset) {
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
    pub fn set_badge_title_position_adjustment(&self, value: UiOffset) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UITabBarItem.SystemItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITabBarItem.SystemItem"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTabBarItemSystemItem(pub isize);

impl UiTabBarItemSystemItem {
    /// `UIKit.UITabBarItem.SystemItem.more`.
    pub const MORE: UiTabBarItemSystemItem = UiTabBarItemSystemItem(0);

    /// `UIKit.UITabBarItem.SystemItem.favorites`.
    pub const FAVORITES: UiTabBarItemSystemItem = UiTabBarItemSystemItem(1);

    /// `UIKit.UITabBarItem.SystemItem.featured`.
    pub const FEATURED: UiTabBarItemSystemItem = UiTabBarItemSystemItem(2);

    /// `UIKit.UITabBarItem.SystemItem.topRated`.
    pub const TOP_RATED: UiTabBarItemSystemItem = UiTabBarItemSystemItem(3);

    /// `UIKit.UITabBarItem.SystemItem.recents`.
    pub const RECENTS: UiTabBarItemSystemItem = UiTabBarItemSystemItem(4);

    /// `UIKit.UITabBarItem.SystemItem.contacts`.
    pub const CONTACTS: UiTabBarItemSystemItem = UiTabBarItemSystemItem(5);

    /// `UIKit.UITabBarItem.SystemItem.history`.
    pub const HISTORY: UiTabBarItemSystemItem = UiTabBarItemSystemItem(6);

    /// `UIKit.UITabBarItem.SystemItem.bookmarks`.
    pub const BOOKMARKS: UiTabBarItemSystemItem = UiTabBarItemSystemItem(7);

    /// `UIKit.UITabBarItem.SystemItem.search`.
    pub const SEARCH: UiTabBarItemSystemItem = UiTabBarItemSystemItem(8);

    /// `UIKit.UITabBarItem.SystemItem.downloads`.
    pub const DOWNLOADS: UiTabBarItemSystemItem = UiTabBarItemSystemItem(9);

    /// `UIKit.UITabBarItem.SystemItem.mostRecent`.
    pub const MOST_RECENT: UiTabBarItemSystemItem = UiTabBarItemSystemItem(10);

    /// `UIKit.UITabBarItem.SystemItem.mostViewed`.
    pub const MOST_VIEWED: UiTabBarItemSystemItem = UiTabBarItemSystemItem(11);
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
