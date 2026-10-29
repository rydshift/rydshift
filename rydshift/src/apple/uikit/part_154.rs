// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiContentUnavailableConfiguration {
    /// `UIKit.UIContentUnavailableConfiguration.empty()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "empty()"))]
    pub fn empty(platform: Platform) -> UiContentUnavailableConfiguration {
        platform.never()
    }

    /// `UIKit.UIContentUnavailableConfiguration.loading()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "loading()"))]
    pub fn loading(platform: Platform) -> UiContentUnavailableConfiguration {
        platform.never()
    }

    /// `UIKit.UIContentUnavailableConfiguration.search()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "search()"))]
    pub fn search(platform: Platform) -> UiContentUnavailableConfiguration {
        platform.never()
    }

    /// `UIKit.UIContentUnavailableConfiguration.updated(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updated(for:)"))]
    pub fn updated(&self, state: &AnyUiConfigurationState) -> UiContentUnavailableConfiguration {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&mut self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.imageProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageProperties"))]
    pub fn image_properties(&self) -> UiContentUnavailableConfigurationImageProperties {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.imageProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageProperties", set))]
    pub fn set_image_properties(
        &mut self,
        value: &UiContentUnavailableConfigurationImageProperties,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text", set))]
    pub fn set_text(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiContentUnavailableConfiguration {
    /// `UIKit.UIContentUnavailableConfiguration.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText"))]
    pub fn attributed_text(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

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
}

impl UiContentUnavailableConfiguration {
    /// `UIKit.UIContentUnavailableConfiguration.button`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "button"))]
    pub fn button(&self) -> UiButtonConfiguration {
        match self.absent {}
    }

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
}
