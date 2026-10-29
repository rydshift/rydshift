// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTabBarItem {
    /// Sets `UIKit.UITabBarItem.titlePositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlePositionAdjustment", set)
    )]
    pub fn set_title_position_adjustment(&self, value: UiOffset) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarItem.badgeColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeColor"))]
    pub fn badge_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarItem.badgeColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeColor", set))]
    pub fn set_badge_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarItem.standardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardAppearance"))]
    pub fn standard_appearance(&self) -> Option<UiTabBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarItem.standardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardAppearance", set))]
    pub fn set_standard_appearance(&self, value: Option<&UiTabBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarItem.scrollEdgeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollEdgeAppearance"))]
    pub fn scroll_edge_appearance(&self) -> Option<UiTabBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarItem.scrollEdgeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollEdgeAppearance", set))]
    pub fn set_scroll_edge_appearance(&self, value: Option<&UiTabBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarItem.frame(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frame(in:)"))]
    pub fn frame(&self, reference_view: &UiView) -> Option<CgRect> {
        let _ = reference_view;
        match self.absent {}
    }

    /// `UIKit.UITabBarItem.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarItem.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UITabBarItemAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITabBarItemAppearance", main_actor)
)]
pub struct UiTabBarItemAppearance {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabBarItemAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabBarItemAppearance {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITabBarItemAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabBarItemAppearance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabBarItemAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTabBarItemAppearance {
    /// `UIKit.UITabBarItemAppearance.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTabBarItemAppearance {
        main.never()
    }

    /// `UIKit.UITabBarItemAppearance.init(style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:)"))]
    pub fn with_style(
        main: MainThread,
        style: UiTabBarItemAppearanceStyle,
    ) -> UiTabBarItemAppearance {
        let _ = style;
        main.never()
    }

    /// `UIKit.UITabBarItemAppearance.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> UiTabBarItemAppearance {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITabBarItemAppearance.copy()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "copy()"))]
    pub fn copy(&self) -> UiTabBarItemAppearance {
        match self.absent {}
    }

    /// `UIKit.UITabBarItemAppearance.configureWithDefault(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "configureWithDefault(for:)"))]
    pub fn configure_with_default(&self, style: UiTabBarItemAppearanceStyle) {
        let _ = style;
        match self.absent {}
    }

    /// `UIKit.UITabBarItemAppearance.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "normal"))]
    pub fn normal(&self) -> UiTabBarItemStateAppearance {
        match self.absent {}
    }

    /// `UIKit.UITabBarItemAppearance.selected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selected"))]
    pub fn selected(&self) -> UiTabBarItemStateAppearance {
        match self.absent {}
    }

    /// `UIKit.UITabBarItemAppearance.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "disabled"))]
    pub fn disabled(&self) -> UiTabBarItemStateAppearance {
        match self.absent {}
    }

    /// `UIKit.UITabBarItemAppearance.focused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focused"))]
    pub fn focused(&self) -> UiTabBarItemStateAppearance {
        match self.absent {}
    }

    /// `UIKit.UITabBarItemAppearance.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl UiTabBarItemAppearance {
    /// `UIKit.UITabBarItemAppearance.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UITabBarItemAppearance.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITabBarItemAppearance.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTabBarItemAppearanceStyle(pub isize);

impl UiTabBarItemAppearanceStyle {
    /// `UIKit.UITabBarItemAppearance.Style.stacked`.
    pub const STACKED: UiTabBarItemAppearanceStyle = UiTabBarItemAppearanceStyle(0);

    /// `UIKit.UITabBarItemAppearance.Style.inline`.
    pub const INLINE: UiTabBarItemAppearanceStyle = UiTabBarItemAppearanceStyle(1);

    /// `UIKit.UITabBarItemAppearance.Style.compactInline`.
    pub const COMPACT_INLINE: UiTabBarItemAppearanceStyle = UiTabBarItemAppearanceStyle(2);
}

/// `UIKit.UITabBar.ItemPositioning`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITabBar.ItemPositioning"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTabBarItemPositioning(pub isize);
