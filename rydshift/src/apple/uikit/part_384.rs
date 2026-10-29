// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyUiTabBarDelegate {
    /// An object that conforms to `UIKit.UITabBarDelegate` by `value`'s impl of `UiTabBarDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTabBarDelegate>(main: MainThread, value: T) -> AnyUiTabBarDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITabBarDelegate`, which a type conforms to through an adapter: `AnyUiTabBarDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITabBarDelegate"))]
pub trait UiTabBarDelegate: Sized + 'static {
    /// `UIKit.UITabBarDelegate.tabBar(_:didBeginCustomizing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBar(_:didBeginCustomizing:)")
    )]
    fn tab_bar_did_begin_customizing(
        &self,
        main: MainThread,
        tab_bar: UiTabBar,
        items: Vec<UiTabBarItem>,
    ) {
        let _ = (tab_bar, items);
        main.never()
    }

    /// `UIKit.UITabBarDelegate.tabBar(_:didEndCustomizing:changed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBar(_:didEndCustomizing:changed:)")
    )]
    fn tab_bar_did_end_customizing_changed(
        &self,
        main: MainThread,
        tab_bar: UiTabBar,
        items: Vec<UiTabBarItem>,
        changed: bool,
    ) {
        let _ = (tab_bar, items, changed);
        main.never()
    }

    /// `UIKit.UITabBarDelegate.tabBar(_:didSelect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "tabBar(_:didSelect:)"))]
    fn tab_bar_did_select(&self, main: MainThread, tab_bar: UiTabBar, item: UiTabBarItem) {
        let _ = (tab_bar, item);
        main.never()
    }

    /// `UIKit.UITabBarDelegate.tabBar(_:willBeginCustomizing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBar(_:willBeginCustomizing:)")
    )]
    fn tab_bar_will_begin_customizing(
        &self,
        main: MainThread,
        tab_bar: UiTabBar,
        items: Vec<UiTabBarItem>,
    ) {
        let _ = (tab_bar, items);
        main.never()
    }

    /// `UIKit.UITabBarDelegate.tabBar(_:willEndCustomizing:changed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tabBar(_:willEndCustomizing:changed:)")
    )]
    fn tab_bar_will_end_customizing_changed(
        &self,
        main: MainThread,
        tab_bar: UiTabBar,
        items: Vec<UiTabBarItem>,
        changed: bool,
    ) {
        let _ = (tab_bar, items, changed);
        main.never()
    }
}

/// `UIKit.UITabBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITabBarItem", main_actor)
)]
pub struct UiTabBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabBarItem {
    /// The value as a `UIKit.UIBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_bar_item(&self) -> UiBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITabBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTabBarItem {
    /// `UIKit.UITabBarItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTabBarItem {
        main.never()
    }

    /// `UIKit.UITabBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTabBarItem> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITabBarItem.init(title:image:tag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(title:image:tag:)"))]
    pub fn with_title_image_tag(
        main: MainThread,
        title: Option<&str>,
        image: Option<&UiImage>,
        tag: isize,
    ) -> UiTabBarItem {
        let _ = (title, image, tag);
        main.never()
    }

    /// `UIKit.UITabBarItem.init(title:image:selectedImage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(title:image:selectedImage:)")
    )]
    pub fn with_title_image_selected_image(
        main: MainThread,
        title: Option<&str>,
        image: Option<&UiImage>,
        selected_image: Option<&UiImage>,
    ) -> UiTabBarItem {
        let _ = (title, image, selected_image);
        main.never()
    }

    /// `UIKit.UITabBarItem.init(tabBarSystemItem:tag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(tabBarSystemItem:tag:)"))]
    pub fn with_tab_bar_system_item_tag(
        main: MainThread,
        system_item: UiTabBarItemSystemItem,
        tag: isize,
    ) -> UiTabBarItem {
        let _ = (system_item, tag);
        main.never()
    }

    /// `UIKit.UITabBarItem.selectedImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedImage"))]
    pub fn selected_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarItem.selectedImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedImage", set))]
    pub fn set_selected_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarItem.badgeValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeValue"))]
    pub fn badge_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarItem.badgeValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeValue", set))]
    pub fn set_badge_value(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarItem.titlePositionAdjustment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titlePositionAdjustment"))]
    pub fn title_position_adjustment(&self) -> UiOffset {
        match self.absent {}
    }
}
