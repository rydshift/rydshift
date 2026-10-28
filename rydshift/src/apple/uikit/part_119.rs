// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiContentUnavailableConfigurationTextProperties {
    /// `UIKit.UIContentUnavailableConfiguration.TextProperties.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> UiFont {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.TextProperties.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&mut self, value: &UiFont) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.TextProperties.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> UiColor {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.TextProperties.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&mut self, value: &UiColor) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.TextProperties.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode"))]
    pub fn line_break_mode(&self) -> NsLineBreakMode {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.TextProperties.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode", set))]
    pub fn set_line_break_mode(&mut self, value: NsLineBreakMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.TextProperties.numberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfLines"))]
    pub fn number_of_lines(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.TextProperties.numberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfLines", set))]
    pub fn set_number_of_lines(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.TextProperties.adjustsFontSizeToFitWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "adjustsFontSizeToFitWidth"))]
    pub fn adjusts_font_size_to_fit_width(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.TextProperties.adjustsFontSizeToFitWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontSizeToFitWidth", set)
    )]
    pub fn set_adjusts_font_size_to_fit_width(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiContentUnavailableConfigurationTextProperties {
    /// `UIKit.UIContentUnavailableConfiguration.TextProperties.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor"))]
    pub fn minimum_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.TextProperties.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor", set))]
    pub fn set_minimum_scale_factor(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.TextProperties.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation")
    )]
    pub fn allows_default_tightening_for_truncation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.TextProperties.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation", set)
    )]
    pub fn set_allows_default_tightening_for_truncation(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.TextProperties.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.TextProperties.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.TextProperties.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}
