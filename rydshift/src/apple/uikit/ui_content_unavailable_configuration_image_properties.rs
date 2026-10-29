// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIContentUnavailableConfiguration.ImageProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIContentUnavailableConfiguration.ImageProperties")
)]
pub struct UiContentUnavailableConfigurationImageProperties {
    pub(crate) absent: Absent,
}

impl Clone for UiContentUnavailableConfigurationImageProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiContentUnavailableConfigurationImageProperties {
    /// `UIKit.UIContentUnavailableConfiguration.ImageProperties.preferredSymbolConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSymbolConfiguration")
    )]
    pub fn preferred_symbol_configuration(&self) -> Option<UiImageSymbolConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.ImageProperties.preferredSymbolConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSymbolConfiguration", set)
    )]
    pub fn set_preferred_symbol_configuration(
        &mut self,
        value: Option<&UiImageSymbolConfiguration>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.ImageProperties.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.ImageProperties.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.ImageProperties.cornerRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadius"))]
    pub fn corner_radius(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.ImageProperties.cornerRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadius", set))]
    pub fn set_corner_radius(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.ImageProperties.maximumSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumSize"))]
    pub fn maximum_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.ImageProperties.maximumSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumSize", set))]
    pub fn set_maximum_size(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.ImageProperties.accessibilityIgnoresInvertColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIgnoresInvertColors")
    )]
    pub fn accessibility_ignores_invert_colors(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.ImageProperties.accessibilityIgnoresInvertColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIgnoresInvertColors", set)
    )]
    pub fn set_accessibility_ignores_invert_colors(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiContentUnavailableConfigurationImageProperties {
    /// `UIKit.UIContentUnavailableConfiguration.ImageProperties.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.ImageProperties.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.ImageProperties.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `UIKit.UIContentUnavailableConfigurationState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIContentUnavailableConfigurationState")
)]
pub struct UiContentUnavailableConfigurationState {
    pub(crate) absent: Absent,
}

impl Clone for UiContentUnavailableConfigurationState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiContentUnavailableConfigurationState {
    /// `UIKit.UIContentUnavailableConfigurationState.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> UiTraitCollection {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfigurationState.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection", set))]
    pub fn set_trait_collection(&mut self, value: &UiTraitCollection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfigurationState.searchText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchText"))]
    pub fn search_text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfigurationState.searchText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchText", set))]
    pub fn set_search_text(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfigurationState.init(traitCollection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(traitCollection:)"))]
    pub fn with_trait_collection(
        platform: Platform,
        trait_collection: &UiTraitCollection,
    ) -> UiContentUnavailableConfigurationState {
        let _ = trait_collection;
        platform.never()
    }

    /// `UIKit.UIContentUnavailableConfigurationState.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfigurationState.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfigurationState.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `UIKit.UIContentUnavailableConfiguration.TextProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIContentUnavailableConfiguration.TextProperties")
)]
pub struct UiContentUnavailableConfigurationTextProperties {
    pub(crate) absent: Absent,
}

impl Clone for UiContentUnavailableConfigurationTextProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
