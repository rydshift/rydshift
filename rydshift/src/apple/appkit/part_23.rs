// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsAccessibilityRulerMarkerTypeValue {
    /// `AppKit.NSAccessibility.RulerMarkerTypeValue.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAccessibilityRulerMarkerTypeValue {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerMarkerTypeValue.leftTabStop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leftTabStop"))]
    pub fn left_tab_stop(platform: Platform) -> NsAccessibilityRulerMarkerTypeValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerMarkerTypeValue.rightTabStop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rightTabStop"))]
    pub fn right_tab_stop(platform: Platform) -> NsAccessibilityRulerMarkerTypeValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerMarkerTypeValue.centerTabStop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "centerTabStop"))]
    pub fn center_tab_stop(platform: Platform) -> NsAccessibilityRulerMarkerTypeValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerMarkerTypeValue.decimalTabStop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decimalTabStop"))]
    pub fn decimal_tab_stop(platform: Platform) -> NsAccessibilityRulerMarkerTypeValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerMarkerTypeValue.headIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "headIndent"))]
    pub fn head_indent(platform: Platform) -> NsAccessibilityRulerMarkerTypeValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerMarkerTypeValue.tailIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tailIndent"))]
    pub fn tail_indent(platform: Platform) -> NsAccessibilityRulerMarkerTypeValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerMarkerTypeValue.firstLineIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "firstLineIndent"))]
    pub fn first_line_indent(platform: Platform) -> NsAccessibilityRulerMarkerTypeValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerMarkerTypeValue.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> NsAccessibilityRulerMarkerTypeValue {
        platform.never()
    }
}

/// `AppKit.NSAccessibility.RulerUnitValue`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.RulerUnitValue")
)]
pub struct NsAccessibilityRulerUnitValue {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityRulerUnitValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityRulerUnitValue {
    /// `AppKit.NSAccessibility.RulerUnitValue.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAccessibilityRulerUnitValue {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerUnitValue.inches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inches"))]
    pub fn inches(platform: Platform) -> NsAccessibilityRulerUnitValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerUnitValue.centimeters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "centimeters"))]
    pub fn centimeters(platform: Platform) -> NsAccessibilityRulerUnitValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerUnitValue.points`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "points"))]
    pub fn points(platform: Platform) -> NsAccessibilityRulerUnitValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerUnitValue.picas`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "picas"))]
    pub fn picas(platform: Platform) -> NsAccessibilityRulerUnitValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.RulerUnitValue.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> NsAccessibilityRulerUnitValue {
        platform.never()
    }
}

/// `AppKit.NSAccessibilitySearchKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibilitySearchKey")
)]
pub struct NsAccessibilitySearchKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilitySearchKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
