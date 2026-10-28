// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiTraitDisplayScale {
    /// `UIKit.UITraitDisplayScale.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> f64 {
        platform.never()
    }

    /// `UIKit.UITraitDisplayScale.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitDisplayScale.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitDisplayScale.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UITraitEnvironmentLayoutDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITraitEnvironmentLayoutDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTraitEnvironmentLayoutDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftToRight"))]
    LeftToRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightToLeft"))]
    RightToLeft,
}

/// `UIKit.UITraitForceTouchCapability`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitForceTouchCapability")
)]
pub struct UiTraitForceTouchCapability {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitForceTouchCapability {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTraitForceTouchCapability {
    /// `UIKit.UITraitForceTouchCapability.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> UiForceTouchCapability {
        platform.never()
    }

    /// `UIKit.UITraitForceTouchCapability.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitForceTouchCapability.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identifier"))]
    pub fn identifier(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITraitForceTouchCapability.affectsColorAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "affectsColorAppearance")
    )]
    pub fn affects_color_appearance(platform: Platform) -> bool {
        platform.never()
    }
}
