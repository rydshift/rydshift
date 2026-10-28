// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiContentUnavailableConfiguration {
    /// Sets `UIKit.UIContentUnavailableConfiguration.directionalLayoutMargins`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "directionalLayoutMargins", set)
    )]
    pub fn set_directional_layout_margins(&mut self, value: &NsDirectionalEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.imageToTextPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageToTextPadding"))]
    pub fn image_to_text_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.imageToTextPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageToTextPadding", set))]
    pub fn set_image_to_text_padding(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.textToSecondaryTextPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textToSecondaryTextPadding")
    )]
    pub fn text_to_secondary_text_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.textToSecondaryTextPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textToSecondaryTextPadding", set)
    )]
    pub fn set_text_to_secondary_text_padding(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.textToButtonPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textToButtonPadding"))]
    pub fn text_to_button_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.textToButtonPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textToButtonPadding", set))]
    pub fn set_text_to_button_padding(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.buttonToSecondaryButtonPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "buttonToSecondaryButtonPadding")
    )]
    pub fn button_to_secondary_button_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.buttonToSecondaryButtonPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "buttonToSecondaryButtonPadding", set)
    )]
    pub fn set_button_to_secondary_button_padding(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "background"))]
    pub fn background(&self) -> UiBackgroundConfiguration {
        match self.absent {}
    }
}

impl UiContentUnavailableConfiguration {
    /// Sets `UIKit.UIContentUnavailableConfiguration.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "background", set))]
    pub fn set_background(&mut self, value: &UiBackgroundConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `UIKit.UIContentUnavailableConfiguration.Alignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIContentUnavailableConfiguration.Alignment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiContentUnavailableConfigurationAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "natural"))]
    Natural,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
}

/// `UIKit.UIContentUnavailableConfiguration.ButtonProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIContentUnavailableConfiguration.ButtonProperties")
)]
pub struct UiContentUnavailableConfigurationButtonProperties {
    pub(crate) absent: Absent,
}

impl Clone for UiContentUnavailableConfigurationButtonProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
