// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsGroupTouchBarItem {
    /// `AppKit.NSGroupTouchBarItem.init(identifier:items:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:items:)"))]
    pub fn with_identifier_items(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
        items: &[&NsTouchBarItem],
    ) -> NsGroupTouchBarItem {
        let _ = (identifier, items);
        main.never()
    }

    /// `AppKit.NSGroupTouchBarItem.init(identifier:items:allowedCompressionOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(identifier:items:allowedCompressionOptions:)")
    )]
    pub fn with_identifier_items_allowed_compression_options(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
        items: &[&NsTouchBarItem],
        allowed_compression_options: &NsUserInterfaceCompressionOptions,
    ) -> NsGroupTouchBarItem {
        let _ = (identifier, items, allowed_compression_options);
        main.never()
    }

    /// `AppKit.NSGroupTouchBarItem.init(alertStyleWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(alertStyleWithIdentifier:)")
    )]
    pub fn with_alert_style_with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsGroupTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSGroupTouchBarItem.groupTouchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupTouchBar"))]
    pub fn group_touch_bar(&self) -> NsTouchBar {
        match self.absent {}
    }

    /// Sets `AppKit.NSGroupTouchBarItem.groupTouchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupTouchBar", set))]
    pub fn set_group_touch_bar(&self, value: &NsTouchBar) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel"))]
    pub fn customization_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSGroupTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel", set))]
    pub fn set_customization_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.groupUserInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "groupUserInterfaceLayoutDirection")
    )]
    pub fn group_user_interface_layout_direction(&self) -> NsUserInterfaceLayoutDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSGroupTouchBarItem.groupUserInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "groupUserInterfaceLayoutDirection", set)
    )]
    pub fn set_group_user_interface_layout_direction(&self, value: NsUserInterfaceLayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.prefersEqualWidths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersEqualWidths"))]
    pub fn prefers_equal_widths(&self) -> bool {
        match self.absent {}
    }
}

impl NsGroupTouchBarItem {
    /// Sets `AppKit.NSGroupTouchBarItem.prefersEqualWidths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersEqualWidths", set))]
    pub fn set_prefers_equal_widths(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.preferredItemWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredItemWidth"))]
    pub fn preferred_item_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSGroupTouchBarItem.preferredItemWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredItemWidth", set))]
    pub fn set_preferred_item_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.effectiveCompressionOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "effectiveCompressionOptions")
    )]
    pub fn effective_compression_options(&self) -> NsUserInterfaceCompressionOptions {
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.prioritizedCompressionOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prioritizedCompressionOptions")
    )]
    pub fn prioritized_compression_options(&self) -> Vec<NsUserInterfaceCompressionOptions> {
        match self.absent {}
    }

    /// Sets `AppKit.NSGroupTouchBarItem.prioritizedCompressionOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prioritizedCompressionOptions", set)
    )]
    pub fn set_prioritized_compression_options(
        &self,
        value: &[&NsUserInterfaceCompressionOptions],
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsGroupTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSGroupTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsGroupTouchBarItem> {
        let _ = coder;
        main.never()
    }
}

/// `AppKit.NSHapticFeedbackManager`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSHapticFeedbackManager")
)]
pub struct NsHapticFeedbackManager {
    pub(crate) absent: Absent,
}

impl Clone for NsHapticFeedbackManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsHapticFeedbackManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSHapticFeedbackManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsHapticFeedbackManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsHapticFeedbackManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsHapticFeedbackManager {
    /// `AppKit.NSHapticFeedbackManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsHapticFeedbackManager {
        platform.never()
    }
}

/// `AppKit.NSHapticFeedbackManager.FeedbackPattern`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSHapticFeedbackManager.FeedbackPattern")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsHapticFeedbackManagerFeedbackPattern {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "generic"))]
    Generic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignment"))]
    Alignment,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "levelChange"))]
    LevelChange,
}

/// `AppKit.NSHapticFeedbackManager.PerformanceTime`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSHapticFeedbackManager.PerformanceTime")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsHapticFeedbackManagerPerformanceTime {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "now"))]
    Now,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "drawCompleted"))]
    DrawCompleted,
}
