// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiContentUnavailableConfiguration {
    /// Sets `UIKit.UIContentUnavailableConfiguration.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText", set))]
    pub fn set_attributed_text(&mut self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.textProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textProperties"))]
    pub fn text_properties(&self) -> UiContentUnavailableConfigurationTextProperties {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.textProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textProperties", set))]
    pub fn set_text_properties(&mut self, value: &UiContentUnavailableConfigurationTextProperties) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.secondaryText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryText"))]
    pub fn secondary_text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.secondaryText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryText", set))]
    pub fn set_secondary_text(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.secondaryAttributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryAttributedText"))]
    pub fn secondary_attributed_text(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.secondaryAttributedText`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "secondaryAttributedText", set)
    )]
    pub fn set_secondary_attributed_text(&mut self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.secondaryTextProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryTextProperties"))]
    pub fn secondary_text_properties(&self) -> UiContentUnavailableConfigurationTextProperties {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.secondaryTextProperties`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "secondaryTextProperties", set)
    )]
    pub fn set_secondary_text_properties(
        &mut self,
        value: &UiContentUnavailableConfigurationTextProperties,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.button`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "button"))]
    pub fn button(&self) -> UiButtonConfiguration {
        match self.absent {}
    }
}

impl UiContentUnavailableConfiguration {
    /// Sets `UIKit.UIContentUnavailableConfiguration.button`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "button", set))]
    pub fn set_button(&mut self, value: &UiButtonConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.buttonProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonProperties"))]
    pub fn button_properties(&self) -> UiContentUnavailableConfigurationButtonProperties {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.buttonProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonProperties", set))]
    pub fn set_button_properties(
        &mut self,
        value: &UiContentUnavailableConfigurationButtonProperties,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.secondaryButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryButton"))]
    pub fn secondary_button(&self) -> UiButtonConfiguration {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.secondaryButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryButton", set))]
    pub fn set_secondary_button(&mut self, value: &UiButtonConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.secondaryButtonProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryButtonProperties"))]
    pub fn secondary_button_properties(&self) -> UiContentUnavailableConfigurationButtonProperties {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.secondaryButtonProperties`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "secondaryButtonProperties", set)
    )]
    pub fn set_secondary_button_properties(
        &mut self,
        value: &UiContentUnavailableConfigurationButtonProperties,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> UiContentUnavailableConfigurationAlignment {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: UiContentUnavailableConfigurationAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.directionalLayoutMargins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "directionalLayoutMargins"))]
    pub fn directional_layout_margins(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }
}

impl UiContentUnavailableConfiguration {
    /// Sets `UIKit.UIContentUnavailableConfiguration.directionalLayoutMargins`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "directionalLayoutMargins", set)
    )]
    pub fn set_directional_layout_margins(&mut self, value: NsDirectionalEdgeInsets) {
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
