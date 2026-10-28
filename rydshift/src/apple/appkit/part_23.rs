// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityParameterizedAttribute {
    /// `AppKit.NSAccessibility.ParameterizedAttribute.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAccessibilityParameterizedAttribute {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.lineForIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lineForIndex"))]
    pub fn line_for_index(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.rangeForLine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rangeForLine"))]
    pub fn range_for_line(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.stringForRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "stringForRange"))]
    pub fn string_for_range(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.rangeForPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rangeForPosition"))]
    pub fn range_for_position(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.rangeForIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rangeForIndex"))]
    pub fn range_for_index(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.boundsForRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "boundsForRange"))]
    pub fn bounds_for_range(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.rtfForRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rtfForRange"))]
    pub fn rtf_for_range(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.styleRangeForIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "styleRangeForIndex"))]
    pub fn style_range_for_index(platform: Platform) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }

    /// `AppKit.NSAccessibility.ParameterizedAttribute.attributedStringForRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "attributedStringForRange")
    )]
    pub fn attributed_string_for_range(
        platform: Platform,
    ) -> NsAccessibilityParameterizedAttribute {
        platform.never()
    }
}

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
    rydshift_tool::apple(raw = "AppKit.NSAccessibilityPriorityLevel")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsAccessibilityPriorityLevel(pub isize);

impl NsAccessibilityPriorityLevel {
    /// `AppKit.NSAccessibilityPriorityLevel.low`.
    pub const LOW: NsAccessibilityPriorityLevel = NsAccessibilityPriorityLevel(10);

    /// `AppKit.NSAccessibilityPriorityLevel.medium`.
    pub const MEDIUM: NsAccessibilityPriorityLevel = NsAccessibilityPriorityLevel(50);

    /// `AppKit.NSAccessibilityPriorityLevel.high`.
    pub const HIGH: NsAccessibilityPriorityLevel = NsAccessibilityPriorityLevel(90);
}

/// `any AppKit.NSAccessibilityProgressIndicator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilityProgressIndicator")
)]
pub struct AnyNsAccessibilityProgressIndicator {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityProgressIndicator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityProgressIndicator {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityProgressIndicator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any AppKit.NSAccessibilityProtocol`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilityProtocol")
)]
pub struct AnyNsAccessibilityProtocol {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityProtocol {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityProtocol {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityProtocol) -> bool {
        let _ = other;
        match self.absent {}
    }
}
