// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiListContentConfiguration {
    /// Sets `UIKit.UIListContentConfiguration.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&mut self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.imageProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageProperties"))]
    pub fn image_properties(&self) -> UiListContentConfigurationImageProperties {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.imageProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageProperties", set))]
    pub fn set_image_properties(&mut self, value: &UiListContentConfigurationImageProperties) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text", set))]
    pub fn set_text(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText"))]
    pub fn attributed_text(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText", set))]
    pub fn set_attributed_text(&mut self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.textProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textProperties"))]
    pub fn text_properties(&self) -> UiListContentConfigurationTextProperties {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.textProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textProperties", set))]
    pub fn set_text_properties(&mut self, value: &UiListContentConfigurationTextProperties) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.secondaryText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryText"))]
    pub fn secondary_text(&self) -> Option<String> {
        match self.absent {}
    }
}

impl UiListContentConfiguration {
    /// Sets `UIKit.UIListContentConfiguration.secondaryText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryText", set))]
    pub fn set_secondary_text(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.secondaryAttributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryAttributedText"))]
    pub fn secondary_attributed_text(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.secondaryAttributedText`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "secondaryAttributedText", set)
    )]
    pub fn set_secondary_attributed_text(&mut self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.secondaryTextProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryTextProperties"))]
    pub fn secondary_text_properties(&self) -> UiListContentConfigurationTextProperties {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.secondaryTextProperties`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "secondaryTextProperties", set)
    )]
    pub fn set_secondary_text_properties(
        &mut self,
        value: &UiListContentConfigurationTextProperties,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.directionalLayoutMargins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "directionalLayoutMargins"))]
    pub fn directional_layout_margins(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.directionalLayoutMargins`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "directionalLayoutMargins", set)
    )]
    pub fn set_directional_layout_margins(&mut self, value: &NsDirectionalEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.prefersSideBySideTextAndSecondaryText`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersSideBySideTextAndSecondaryText")
    )]
    pub fn prefers_side_by_side_text_and_secondary_text(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.prefersSideBySideTextAndSecondaryText`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersSideBySideTextAndSecondaryText", set)
    )]
    pub fn set_prefers_side_by_side_text_and_secondary_text(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.imageToTextPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageToTextPadding"))]
    pub fn image_to_text_padding(&self) -> f64 {
        match self.absent {}
    }
}

impl UiListContentConfiguration {
    /// Sets `UIKit.UIListContentConfiguration.imageToTextPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageToTextPadding", set))]
    pub fn set_image_to_text_padding(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.textToSecondaryTextHorizontalPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textToSecondaryTextHorizontalPadding")
    )]
    pub fn text_to_secondary_text_horizontal_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.textToSecondaryTextHorizontalPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textToSecondaryTextHorizontalPadding", set)
    )]
    pub fn set_text_to_secondary_text_horizontal_padding(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.textToSecondaryTextVerticalPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textToSecondaryTextVerticalPadding")
    )]
    pub fn text_to_secondary_text_vertical_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.textToSecondaryTextVerticalPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textToSecondaryTextVerticalPadding", set)
    )]
    pub fn set_text_to_secondary_text_vertical_padding(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha"))]
    pub fn alpha(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha", set))]
    pub fn set_alpha(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}
