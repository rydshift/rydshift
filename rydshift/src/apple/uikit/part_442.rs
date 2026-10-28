// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiTraitCollection {
    /// `UIKit.UITraitCollection.hdrHeadroomUsageLimit`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "hdrHeadroomUsageLimit",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn hdr_headroom_usage_limit(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> UihdrHeadroomUsageLimit {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.init(hdrHeadroomUsageLimit:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(hdrHeadroomUsageLimit:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn with_hdr_headroom_usage_limit(
        platform: Platform,
        since: SinceIos26_0Catalyst26_0,
        hdr_headroom_usage_limit: UihdrHeadroomUsageLimit,
    ) -> UiTraitCollection {
        let _ = (since, hdr_headroom_usage_limit);
        platform.never()
    }

    /// `UIKit.UITraitCollection.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> UiTraitCollection {
        platform.never()
    }

    /// Sets `UIKit.UITraitCollection.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current", set))]
    pub fn set_current(platform: Platform, value: &UiTraitCollection) {
        let _ = value;
        platform.never()
    }

    /// `UIKit.UITraitCollection.performAsCurrent(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performAsCurrent(_:)", callback = "during")
    )]
    pub fn perform_as_current(&self, actions: Box<dyn FnMut()>) {
        let _ = actions;
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.hasDifferentColorAppearance(comparedTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "hasDifferentColorAppearance(comparedTo:)")
    )]
    pub fn has_different_color_appearance(
        &self,
        trait_collection: Option<&UiTraitCollection>,
    ) -> bool {
        let _ = trait_collection;
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.imageConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageConfiguration"))]
    pub fn image_configuration(&self) -> UiImageConfiguration {
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UITraitCollection.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UITraitDisplayGamut`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitDisplayGamut")
)]
pub struct UiTraitDisplayGamut {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitDisplayGamut {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTraitDisplayGamut {
    /// `UIKit.UITraitDisplayGamut.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> UiDisplayGamut {
        platform.never()
    }

    /// `UIKit.UITraitDisplayGamut.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitDisplayGamut.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitDisplayGamut.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UITraitDisplayScale`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitDisplayScale")
)]
pub struct UiTraitDisplayScale {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitDisplayScale {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
