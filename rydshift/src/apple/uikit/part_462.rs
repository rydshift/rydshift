// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiTraitCollection {
    /// `UIKit.UITraitCollection.init(activeAppearance:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(activeAppearance:)"))]
    pub fn with_active_appearance(
        platform: Platform,
        user_interface_active_appearance: UiUserInterfaceActiveAppearance,
    ) -> UiTraitCollection {
        let _ = user_interface_active_appearance;
        platform.never()
    }

    /// `UIKit.UITraitCollection.activeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activeAppearance"))]
    pub fn active_appearance(&self) -> UiUserInterfaceActiveAppearance {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(toolbarItemPresentationSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(toolbarItemPresentationSize:)")
    )]
    pub fn with_toolbar_item_presentation_size(
        platform: Platform,
        toolbar_item_presentation_size: UinsToolbarItemPresentationSize,
    ) -> UiTraitCollection {
        let _ = toolbar_item_presentation_size;
        platform.never()
    }

    /// `UIKit.UITraitCollection.toolbarItemPresentationSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "toolbarItemPresentationSize")
    )]
    pub fn toolbar_item_presentation_size(&self) -> UinsToolbarItemPresentationSize {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(imageDynamicRange:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageDynamicRange:)"))]
    pub fn with_image_dynamic_range(
        platform: Platform,
        image_dynamic_range: UiImageDynamicRange,
    ) -> UiTraitCollection {
        let _ = image_dynamic_range;
        platform.never()
    }

    /// `UIKit.UITraitCollection.imageDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageDynamicRange"))]
    pub fn image_dynamic_range(&self) -> UiImageDynamicRange {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(sceneCaptureState:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(sceneCaptureState:)"))]
    pub fn with_scene_capture_state(
        platform: Platform,
        scene_capture_state: UiSceneCaptureState,
    ) -> UiTraitCollection {
        let _ = scene_capture_state;
        platform.never()
    }

    /// `UIKit.UITraitCollection.sceneCaptureState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sceneCaptureState"))]
    pub fn scene_capture_state(&self) -> UiSceneCaptureState {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(listEnvironment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(listEnvironment:)"))]
    pub fn with_list_environment(
        platform: Platform,
        list_environment: UiListEnvironment,
    ) -> UiTraitCollection {
        let _ = list_environment;
        platform.never()
    }

    /// `UIKit.UITraitCollection.listEnvironment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "listEnvironment"))]
    pub fn list_environment(&self) -> UiListEnvironment {
        match self.absent {}
    }
}
