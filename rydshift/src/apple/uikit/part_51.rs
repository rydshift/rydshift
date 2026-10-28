// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIAccessibilityScrollDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIAccessibilityScrollDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiAccessibilityScrollDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "up"))]
    Up,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "down"))]
    Down,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "next"))]
    Next,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "previous"))]
    Previous,
}

/// `UIKit.UIAccessibilityTextualContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIAccessibilityTextualContext")
)]
pub struct UiAccessibilityTextualContext {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibilityTextualContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiAccessibilityTextualContext {
    /// `UIKit.UIAccessibilityTextualContext.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiAccessibilityTextualContext {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiAccessibilityTextualContext {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.wordProcessing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wordProcessing"))]
    pub fn word_processing(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.narrative`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrative"))]
    pub fn narrative(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.messaging`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "messaging"))]
    pub fn messaging(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.spreadsheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spreadsheet"))]
    pub fn spreadsheet(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.fileSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileSystem"))]
    pub fn file_system(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.sourceCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sourceCode"))]
    pub fn source_code(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.console`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "console"))]
    pub fn console(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }
}

/// `UIKit.UIAccessibilityTraits`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIAccessibilityTraits")
)]
pub struct UiAccessibilityTraits {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibilityTraits {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
