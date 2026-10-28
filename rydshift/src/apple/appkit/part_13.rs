// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityRole {
    /// `AppKit.NSAccessibility.Role.growArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "growArea"))]
    pub fn grow_area(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.sheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sheet"))]
    pub fn sheet(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.helpTag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "helpTag"))]
    pub fn help_tag(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.matte`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "matte"))]
    pub fn matte(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.ruler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ruler"))]
    pub fn ruler(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.rulerMarker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rulerMarker"))]
    pub fn ruler_marker(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.link`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "link"))]
    pub fn link(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.disclosureTriangle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disclosureTriangle"))]
    pub fn disclosure_triangle(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.grid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "grid"))]
    pub fn grid(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.relevanceIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "relevanceIndicator"))]
    pub fn relevance_indicator(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }
}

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

/// `AppKit.NSAccessibilityRulerMarkerType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSAccessibilityRulerMarkerType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsAccessibilityRulerMarkerType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tabStopLeft"))]
    TabStopLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tabStopRight"))]
    TabStopRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tabStopCenter"))]
    TabStopCenter,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tabStopDecimal"))]
    TabStopDecimal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "indentHead"))]
    IndentHead,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "indentTail"))]
    IndentTail,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "indentFirstLine"))]
    IndentFirstLine,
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
