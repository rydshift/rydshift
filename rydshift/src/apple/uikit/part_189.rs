// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiListContentConfiguration {
    /// `UIKit.UIListContentConfiguration.cell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "cell()"))]
    pub fn cell(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.subtitleCell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "subtitleCell()"))]
    pub fn subtitle_cell(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.valueCell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "valueCell()"))]
    pub fn value_cell(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.header()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "header()"))]
    pub fn header(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.footer()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "footer()"))]
    pub fn footer(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.prominentInsetGroupedHeader()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "prominentInsetGroupedHeader()")
    )]
    pub fn prominent_inset_grouped_header(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.extraProminentInsetGroupedHeader()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "extraProminentInsetGroupedHeader()")
    )]
    pub fn extra_prominent_inset_grouped_header(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.accompaniedSidebarCell()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "accompaniedSidebarCell()")
    )]
    pub fn accompanied_sidebar_cell(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.accompaniedSidebarSubtitleCell()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "accompaniedSidebarSubtitleCell()")
    )]
    pub fn accompanied_sidebar_subtitle_cell(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }
}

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
