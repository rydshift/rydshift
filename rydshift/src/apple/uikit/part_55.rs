// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAccessibilityLocationDescriptor {
    /// `UIKit.UIAccessibilityLocationDescriptor.init(name:view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:view:)"))]
    pub fn with_name_view(
        main: MainThread,
        name: &str,
        view: &UiView,
    ) -> UiAccessibilityLocationDescriptor {
        let _ = (name, view);
        main.never()
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.init(name:point:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:point:in:)"))]
    pub fn with_name_point_in(
        main: MainThread,
        name: &str,
        point: CgPoint,
        view: &UiView,
    ) -> UiAccessibilityLocationDescriptor {
        let _ = (name, point, view);
        main.never()
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.init(attributedName:point:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(attributedName:point:in:)")
    )]
    pub fn with_attributed_name_point_in(
        main: MainThread,
        attributed_name: &NsAttributedString,
        point: CgPoint,
        view: &UiView,
    ) -> UiAccessibilityLocationDescriptor {
        let _ = (attributed_name, point, view);
        main.never()
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.point`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "point"))]
    pub fn point(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.attributedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedName"))]
    pub fn attributed_name(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityLocationDescriptor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAccessibilityLocationDescriptor {
        main.never()
    }
}

/// `UIKit.UIAccessibilityNavigationStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIAccessibilityNavigationStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityNavigationStyle(pub isize);

impl UiAccessibilityNavigationStyle {
    /// `UIKit.UIAccessibilityNavigationStyle.automatic`.
    pub const AUTOMATIC: UiAccessibilityNavigationStyle = UiAccessibilityNavigationStyle(0);

    /// `UIKit.UIAccessibilityNavigationStyle.separate`.
    pub const SEPARATE: UiAccessibilityNavigationStyle = UiAccessibilityNavigationStyle(1);

    /// `UIKit.UIAccessibilityNavigationStyle.combined`.
    pub const COMBINED: UiAccessibilityNavigationStyle = UiAccessibilityNavigationStyle(2);
}

/// `UIKit.UIAccessibility.Notification`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIAccessibility.Notification")
)]
pub struct UiAccessibilityNotification {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibilityNotification {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiAccessibilityNotification {
    /// `UIKit.UIAccessibility.Notification.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> UiAccessibilityNotification {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIAccessibility.Notification.screenChanged`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "screenChanged"))]
    pub fn screen_changed(platform: Platform) -> UiAccessibilityNotification {
        platform.never()
    }

    /// `UIKit.UIAccessibility.Notification.layoutChanged`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "layoutChanged"))]
    pub fn layout_changed(platform: Platform) -> UiAccessibilityNotification {
        platform.never()
    }

    /// `UIKit.UIAccessibility.Notification.announcement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "announcement"))]
    pub fn announcement(platform: Platform) -> UiAccessibilityNotification {
        platform.never()
    }

    /// `UIKit.UIAccessibility.Notification.pageScrolled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pageScrolled"))]
    pub fn page_scrolled(platform: Platform) -> UiAccessibilityNotification {
        platform.never()
    }

    /// `UIKit.UIAccessibility.Notification.pauseAssistiveTechnology`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pauseAssistiveTechnology")
    )]
    pub fn pause_assistive_technology(platform: Platform) -> UiAccessibilityNotification {
        platform.never()
    }

    /// `UIKit.UIAccessibility.Notification.resumeAssistiveTechnology`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "resumeAssistiveTechnology")
    )]
    pub fn resume_assistive_technology(platform: Platform) -> UiAccessibilityNotification {
        platform.never()
    }
}

/// `UIKit.UIAccessibilityPriority`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIAccessibilityPriority")
)]
pub struct UiAccessibilityPriority {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibilityPriority {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiAccessibilityPriority {
    /// `UIKit.UIAccessibilityPriority.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiAccessibilityPriority {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIAccessibilityPriority.high`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "high"))]
    pub fn high(platform: Platform) -> UiAccessibilityPriority {
        platform.never()
    }

    /// `UIKit.UIAccessibilityPriority.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> UiAccessibilityPriority {
        platform.never()
    }

    /// `UIKit.UIAccessibilityPriority.low`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "low"))]
    pub fn low(platform: Platform) -> UiAccessibilityPriority {
        platform.never()
    }
}

/// `any UIKit.UIAccessibilityReadingContent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIAccessibilityReadingContent")
)]
pub struct AnyUiAccessibilityReadingContent {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiAccessibilityReadingContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiAccessibilityReadingContent {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiAccessibilityReadingContent) -> bool {
        let _ = other;
        match self.absent {}
    }
}
