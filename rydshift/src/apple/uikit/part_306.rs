// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTabBar {
    /// `UIKit.UITabBar.itemPositioning`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemPositioning"))]
    pub fn item_positioning(&self) -> UiTabBarItemPositioning {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.itemPositioning`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemPositioning", set))]
    pub fn set_item_positioning(&self, value: UiTabBarItemPositioning) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBar.itemWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemWidth"))]
    pub fn item_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.itemWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemWidth", set))]
    pub fn set_item_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBar.itemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSpacing"))]
    pub fn item_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.itemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSpacing", set))]
    pub fn set_item_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBar.barStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barStyle"))]
    pub fn bar_style(&self) -> UiBarStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.barStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barStyle", set))]
    pub fn set_bar_style(&self, value: UiBarStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBar.isTranslucent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTranslucent"))]
    pub fn is_translucent(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.isTranslucent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTranslucent", set))]
    pub fn set_is_translucent(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiTabBar {
    /// `UIKit.UITabBar.standardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardAppearance"))]
    pub fn standard_appearance(&self) -> UiTabBarAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.standardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardAppearance", set))]
    pub fn set_standard_appearance(&self, value: &UiTabBarAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBar.scrollEdgeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollEdgeAppearance"))]
    pub fn scroll_edge_appearance(&self) -> Option<UiTabBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.scrollEdgeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollEdgeAppearance", set))]
    pub fn set_scroll_edge_appearance(&self, value: Option<&UiTabBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBar.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiTabBar {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UITabBar.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTabBar> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITabBar.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTabBar {
        main.never()
    }

    /// `UIKit.UITabBar.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UITabBarAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITabBarAppearance", main_actor)
)]
pub struct UiTabBarAppearance {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabBarAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabBarAppearance {
    /// The value as a `UIKit.UIBarAppearance`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_bar_appearance(&self) -> UiBarAppearance {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITabBarAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabBarAppearance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabBarAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}
