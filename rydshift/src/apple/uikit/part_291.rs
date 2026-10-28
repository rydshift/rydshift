// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
}

/// `UIKit.UITabBarItemAppearance.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITabBarItemAppearance.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTabBarItemAppearanceStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "stacked"))]
    Stacked,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inline"))]
    Inline,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "compactInline"))]
    CompactInline,
}

/// `UIKit.UITabBar.ItemPositioning`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITabBar.ItemPositioning")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTabBarItemPositioning {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fill"))]
    Fill,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "centered"))]
    Centered,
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
