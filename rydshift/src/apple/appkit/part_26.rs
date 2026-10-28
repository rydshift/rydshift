// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityRole {
    /// `AppKit.NSAccessibility.Role.dateTimeAreaRole`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dateTimeAreaRole"))]
    pub fn date_time_area_role(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.levelIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "levelIndicator"))]
    pub fn level_indicator(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.cell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cell"))]
    pub fn cell(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.popover`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "popover"))]
    pub fn popover(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.pageRole`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pageRole"))]
    pub fn page_role(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.headingRole`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "headingRole", available = "macOS 26.0")
    )]
    pub fn heading_role(platform: Platform, since: SinceMacos26_0) -> NsAccessibilityRole {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.listMarkerRole`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "listMarkerRole", available = "macOS 26.0")
    )]
    pub fn list_marker_role(platform: Platform, since: SinceMacos26_0) -> NsAccessibilityRole {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.webAreaRole`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "webAreaRole", available = "macOS 26.0")
    )]
    pub fn web_area_role(platform: Platform, since: SinceMacos26_0) -> NsAccessibilityRole {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.layoutArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "layoutArea"))]
    pub fn layout_area(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.layoutItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "layoutItem"))]
    pub fn layout_item(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }
}

impl NsAccessibilityRole {
    /// `AppKit.NSAccessibility.Role.handle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "handle"))]
    pub fn handle(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.description(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "description(with:)"))]
    pub fn description_with(&self, subrole: Option<&NsAccessibilitySubrole>) -> Option<String> {
        let _ = subrole;
        match self.absent {}
    }

    /// `AppKit.NSAccessibility.Role.description(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "description(for:)"))]
    pub fn description_for(platform: Platform, element: &NsObject) -> Option<String> {
        let _ = element;
        platform.never()
    }
}

/// `any AppKit.NSAccessibilityRow`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSAccessibilityRow"))]
pub struct AnyNsAccessibilityRow {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityRow {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityRow {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityRow) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSAccessibilityRulerMarkerType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSAccessibilityRulerMarkerType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsAccessibilityRulerMarkerType(pub isize);

impl NsAccessibilityRulerMarkerType {
    /// `AppKit.NSAccessibilityRulerMarkerType.unknown`.
    pub const UNKNOWN: NsAccessibilityRulerMarkerType = NsAccessibilityRulerMarkerType(0);

    /// `AppKit.NSAccessibilityRulerMarkerType.tabStopLeft`.
    pub const TAB_STOP_LEFT: NsAccessibilityRulerMarkerType = NsAccessibilityRulerMarkerType(1);

    /// `AppKit.NSAccessibilityRulerMarkerType.tabStopRight`.
    pub const TAB_STOP_RIGHT: NsAccessibilityRulerMarkerType = NsAccessibilityRulerMarkerType(2);

    /// `AppKit.NSAccessibilityRulerMarkerType.tabStopCenter`.
    pub const TAB_STOP_CENTER: NsAccessibilityRulerMarkerType = NsAccessibilityRulerMarkerType(3);

    /// `AppKit.NSAccessibilityRulerMarkerType.tabStopDecimal`.
    pub const TAB_STOP_DECIMAL: NsAccessibilityRulerMarkerType = NsAccessibilityRulerMarkerType(4);

    /// `AppKit.NSAccessibilityRulerMarkerType.indentHead`.
    pub const INDENT_HEAD: NsAccessibilityRulerMarkerType = NsAccessibilityRulerMarkerType(5);

    /// `AppKit.NSAccessibilityRulerMarkerType.indentTail`.
    pub const INDENT_TAIL: NsAccessibilityRulerMarkerType = NsAccessibilityRulerMarkerType(6);

    /// `AppKit.NSAccessibilityRulerMarkerType.indentFirstLine`.
    pub const INDENT_FIRST_LINE: NsAccessibilityRulerMarkerType = NsAccessibilityRulerMarkerType(7);
}

/// `AppKit.NSAccessibility.RulerMarkerTypeValue`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.RulerMarkerTypeValue")
)]
pub struct NsAccessibilityRulerMarkerTypeValue {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityRulerMarkerTypeValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
