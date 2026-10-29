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

impl AnyUiAccessibilityReadingContent {
    /// An object that conforms to `UIKit.UIAccessibilityReadingContent` by `value`'s impl of `UiAccessibilityReadingContent`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiAccessibilityReadingContent>(
        main: MainThread,
        value: T,
    ) -> AnyUiAccessibilityReadingContent {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIAccessibilityReadingContent`, which a type conforms to through an adapter: `AnyUiAccessibilityReadingContent::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIAccessibilityReadingContent")
)]
pub trait UiAccessibilityReadingContent: Sized + 'static {
    /// `UIKit.UIAccessibilityReadingContent.accessibilityAttributedContent(forLineNumber:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityAttributedContent(forLineNumber:)")
    )]
    fn accessibility_attributed_content(
        &self,
        main: MainThread,
        line_number: isize,
    ) -> Option<NsAttributedString> {
        let _ = line_number;
        main.never()
    }

    /// `UIKit.UIAccessibilityReadingContent.accessibilityAttributedPageContent()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityAttributedPageContent()")
    )]
    fn accessibility_attributed_page_content(
        &self,
        main: MainThread,
    ) -> Option<NsAttributedString> {
        main.never()
    }

    /// `UIKit.UIAccessibilityReadingContent.accessibilityContent(forLineNumber:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityContent(forLineNumber:)")
    )]
    fn accessibility_content(&self, main: MainThread, line_number: isize) -> Option<String>;

    /// `UIKit.UIAccessibilityReadingContent.accessibilityFrame(forLineNumber:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityFrame(forLineNumber:)")
    )]
    fn accessibility_frame(&self, main: MainThread, line_number: isize) -> CgRect;

    /// `UIKit.UIAccessibilityReadingContent.accessibilityLineNumber(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityLineNumber(for:)")
    )]
    fn accessibility_line_number(&self, main: MainThread, point: CgPoint) -> isize;

    /// `UIKit.UIAccessibilityReadingContent.accessibilityPageContent()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityPageContent()")
    )]
    fn accessibility_page_content(&self, main: MainThread) -> Option<String>;
}

/// `UIKit.UIAccessibilityScrollDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIAccessibilityScrollDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityScrollDirection(pub isize);

impl UiAccessibilityScrollDirection {
    /// `UIKit.UIAccessibilityScrollDirection.right`.
    pub const RIGHT: UiAccessibilityScrollDirection = UiAccessibilityScrollDirection(1);

    /// `UIKit.UIAccessibilityScrollDirection.left`.
    pub const LEFT: UiAccessibilityScrollDirection = UiAccessibilityScrollDirection(2);

    /// `UIKit.UIAccessibilityScrollDirection.up`.
    pub const UP: UiAccessibilityScrollDirection = UiAccessibilityScrollDirection(3);

    /// `UIKit.UIAccessibilityScrollDirection.down`.
    pub const DOWN: UiAccessibilityScrollDirection = UiAccessibilityScrollDirection(4);

    /// `UIKit.UIAccessibilityScrollDirection.next`.
    pub const NEXT: UiAccessibilityScrollDirection = UiAccessibilityScrollDirection(5);

    /// `UIKit.UIAccessibilityScrollDirection.previous`.
    pub const PREVIOUS: UiAccessibilityScrollDirection = UiAccessibilityScrollDirection(6);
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
