// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiContentUnavailableConfigurationButtonProperties {
    /// `UIKit.UIContentUnavailableConfiguration.ButtonProperties.primaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryAction"))]
    pub fn primary_action(&self) -> Option<UiAction> {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.ButtonProperties.primaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryAction", set))]
    pub fn set_primary_action(&mut self, value: Option<&UiAction>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.ButtonProperties.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> Option<UiMenu> {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.ButtonProperties.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&mut self, value: Option<&UiMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.ButtonProperties.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.ButtonProperties.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.ButtonProperties.role`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "role"))]
    pub fn role(&self) -> UiButtonRole {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.ButtonProperties.role`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "role", set))]
    pub fn set_role(&mut self, value: UiButtonRole) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.ButtonProperties.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.ButtonProperties.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

impl UiContentUnavailableConfigurationButtonProperties {
    /// `UIKit.UIContentUnavailableConfiguration.ButtonProperties.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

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
