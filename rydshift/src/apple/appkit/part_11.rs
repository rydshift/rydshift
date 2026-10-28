// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityParameterizedAttribute {
    /// `AppKit.NSAccessibility.ParameterizedAttribute.indexForChildUIElementAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "indexForChildUIElementAttribute",
            available = "macOS 26.0"
        )
    )]
    pub fn index_for_child_ui_element_attribute(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilityParameterizedAttribute {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.indexForChildUIElementInNavigationOrderAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "indexForChildUIElementInNavigationOrderAttribute",
            available = "macOS 26.0"
        )
    )]
    pub fn index_for_child_ui_element_in_navigation_order_attribute(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilityParameterizedAttribute {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.cellForColumnAndRow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cellForColumnAndRow")
    )]
    pub fn cell_for_column_and_row(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.layoutPointForScreenPoint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "layoutPointForScreenPoint")
    )]
    pub fn layout_point_for_screen_point(
        platform: Platform,
    ) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.layoutSizeForScreenSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "layoutSizeForScreenSize")
    )]
    pub fn layout_size_for_screen_size(
        platform: Platform,
    ) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.screenPointForLayoutPoint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "screenPointForLayoutPoint")
    )]
    pub fn screen_point_for_layout_point(
        platform: Platform,
    ) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.screenSizeForLayoutSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "screenSizeForLayoutSize")
    )]
    pub fn screen_size_for_layout_size(
        platform: Platform,
    ) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.uiElementsForSearchPredicateParameterizedAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "uiElementsForSearchPredicateParameterizedAttribute",
            available = "macOS 26.0"
        )
    )]
    pub fn ui_elements_for_search_predicate_parameterized_attribute(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilityParameterizedAttribute {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.resultsForSearchPredicateParameterizedAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "resultsForSearchPredicateParameterizedAttribute")
    )]
    pub fn results_for_search_predicate_parameterized_attribute(
        platform: Platform,
    ) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }
}

/// `AppKit.NSAccessibilityPriorityLevel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSAccessibilityPriorityLevel")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsAccessibilityPriorityLevel {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "low"))]
    Low,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "high"))]
    High,
}

/// `AppKit.NSAccessibility.Role`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.Role")
)]
pub struct NsAccessibilityRole {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityRole {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityRole {
    /// `AppKit.NSAccessibility.Role.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAccessibilityRole {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.button`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "button"))]
    pub fn button(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.radioButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "radioButton"))]
    pub fn radio_button(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.checkBox`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "checkBox"))]
    pub fn check_box(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.slider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "slider"))]
    pub fn slider(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.tabGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tabGroup"))]
    pub fn tab_group(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.textField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textField"))]
    pub fn text_field(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.staticText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "staticText"))]
    pub fn static_text(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.textArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textArea"))]
    pub fn text_area(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }
}
