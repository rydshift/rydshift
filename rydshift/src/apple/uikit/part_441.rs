// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTraitCollection {
    /// `UIKit.UITraitCollection.init(layoutDirection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(layoutDirection:)"))]
    pub fn with_layout_direction(
        platform: Platform,
        layout_direction: UiTraitEnvironmentLayoutDirection,
    ) -> UiTraitCollection {
        let _ = layout_direction;
        platform.never()
    }

    /// `UIKit.UITraitCollection.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection"))]
    pub fn layout_direction(&self) -> UiTraitEnvironmentLayoutDirection {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(displayScale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(displayScale:)"))]
    pub fn with_display_scale(platform: Platform, scale: f64) -> UiTraitCollection {
        let _ = scale;
        platform.never()
    }

    /// `UIKit.UITraitCollection.displayScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayScale"))]
    pub fn display_scale(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(horizontalSizeClass:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(horizontalSizeClass:)"))]
    pub fn with_horizontal_size_class(
        platform: Platform,
        horizontal_size_class: UiUserInterfaceSizeClass,
    ) -> UiTraitCollection {
        let _ = horizontal_size_class;
        platform.never()
    }

    /// `UIKit.UITraitCollection.horizontalSizeClass`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalSizeClass"))]
    pub fn horizontal_size_class(&self) -> UiUserInterfaceSizeClass {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(verticalSizeClass:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(verticalSizeClass:)"))]
    pub fn with_vertical_size_class(
        platform: Platform,
        vertical_size_class: UiUserInterfaceSizeClass,
    ) -> UiTraitCollection {
        let _ = vertical_size_class;
        platform.never()
    }

    /// `UIKit.UITraitCollection.verticalSizeClass`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalSizeClass"))]
    pub fn vertical_size_class(&self) -> UiUserInterfaceSizeClass {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(forceTouchCapability:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forceTouchCapability:)"))]
    pub fn with_force_touch_capability(
        platform: Platform,
        capability: UiForceTouchCapability,
    ) -> UiTraitCollection {
        let _ = capability;
        platform.never()
    }

    /// `UIKit.UITraitCollection.forceTouchCapability`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "forceTouchCapability"))]
    pub fn force_touch_capability(&self) -> UiForceTouchCapability {
        match self.absent {}
    }
}

impl UiTraitCollection {
    /// `UIKit.UITraitCollection.init(preferredContentSizeCategory:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(preferredContentSizeCategory:)")
    )]
    pub fn with_preferred_content_size_category(
        platform: Platform,
        preferred_content_size_category: &UiContentSizeCategory,
    ) -> UiTraitCollection {
        let _ = preferred_content_size_category;
        platform.never()
    }

    /// `UIKit.UITraitCollection.preferredContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredContentSizeCategory")
    )]
    pub fn preferred_content_size_category(&self) -> UiContentSizeCategory {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(displayGamut:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(displayGamut:)"))]
    pub fn with_display_gamut(
        platform: Platform,
        display_gamut: UiDisplayGamut,
    ) -> UiTraitCollection {
        let _ = display_gamut;
        platform.never()
    }

    /// `UIKit.UITraitCollection.displayGamut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayGamut"))]
    pub fn display_gamut(&self) -> UiDisplayGamut {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(accessibilityContrast:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(accessibilityContrast:)"))]
    pub fn with_accessibility_contrast(
        platform: Platform,
        accessibility_contrast: UiAccessibilityContrast,
    ) -> UiTraitCollection {
        let _ = accessibility_contrast;
        platform.never()
    }

    /// `UIKit.UITraitCollection.accessibilityContrast`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityContrast"))]
    pub fn accessibility_contrast(&self) -> UiAccessibilityContrast {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(userInterfaceLevel:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(userInterfaceLevel:)"))]
    pub fn with_user_interface_level(
        platform: Platform,
        user_interface_level: UiUserInterfaceLevel,
    ) -> UiTraitCollection {
        let _ = user_interface_level;
        platform.never()
    }

    /// `UIKit.UITraitCollection.userInterfaceLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userInterfaceLevel"))]
    pub fn user_interface_level(&self) -> UiUserInterfaceLevel {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(legibilityWeight:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(legibilityWeight:)"))]
    pub fn with_legibility_weight(
        platform: Platform,
        legibility_weight: UiLegibilityWeight,
    ) -> UiTraitCollection {
        let _ = legibility_weight;
        platform.never()
    }

    /// `UIKit.UITraitCollection.legibilityWeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "legibilityWeight"))]
    pub fn legibility_weight(&self) -> UiLegibilityWeight {
        match self.absent {}
    }
}
