// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionLayoutListConfiguration {
    /// `UIKit.UICollectionLayoutListConfiguration.init(appearance:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(appearance:)"))]
    pub fn with_appearance(
        platform: Platform,
        appearance: UiCollectionLayoutListConfigurationAppearance,
    ) -> UiCollectionLayoutListConfiguration {
        let _ = appearance;
        platform.never()
    }

    /// `UIKit.UICollectionLayoutListConfiguration.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance"))]
    pub fn appearance(&self) -> UiCollectionLayoutListConfigurationAppearance {
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutListConfiguration.showsSeparators`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsSeparators"))]
    pub fn shows_separators(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutListConfiguration.showsSeparators`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsSeparators", set))]
    pub fn set_shows_separators(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutListConfiguration.separatorConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorConfiguration"))]
    pub fn separator_configuration(&self) -> UiListSeparatorConfiguration {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutListConfiguration.separatorConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "separatorConfiguration", set)
    )]
    pub fn set_separator_configuration(&mut self, value: &UiListSeparatorConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutListConfiguration.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutListConfiguration.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutListConfiguration.headerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerMode"))]
    pub fn header_mode(&self) -> UiCollectionLayoutListConfigurationHeaderMode {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutListConfiguration.headerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerMode", set))]
    pub fn set_header_mode(&mut self, value: UiCollectionLayoutListConfigurationHeaderMode) {
        let _ = value;
        match self.absent {}
    }
}

impl UiCollectionLayoutListConfiguration {
    /// `UIKit.UICollectionLayoutListConfiguration.footerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footerMode"))]
    pub fn footer_mode(&self) -> UiCollectionLayoutListConfigurationFooterMode {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutListConfiguration.footerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footerMode", set))]
    pub fn set_footer_mode(&mut self, value: UiCollectionLayoutListConfigurationFooterMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutListConfiguration.contentHuggingElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentHuggingElements"))]
    pub fn content_hugging_elements(
        &self,
    ) -> UiCollectionLayoutListConfigurationContentHuggingElements {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutListConfiguration.contentHuggingElements`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentHuggingElements", set)
    )]
    pub fn set_content_hugging_elements(
        &mut self,
        value: &UiCollectionLayoutListConfigurationContentHuggingElements,
    ) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICollectionLayoutListConfiguration.Appearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionLayoutListConfiguration.Appearance")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionLayoutListConfigurationAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "plain"))]
    Plain,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "grouped"))]
    Grouped,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "insetGrouped"))]
    InsetGrouped,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sidebar"))]
    Sidebar,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sidebarPlain"))]
    SidebarPlain,
}

/// `UIKit.UICollectionLayoutListConfiguration.ContentHuggingElements`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "UIKit.UICollectionLayoutListConfiguration.ContentHuggingElements"
    )
)]
pub struct UiCollectionLayoutListConfigurationContentHuggingElements {
    pub(crate) absent: Absent,
}

impl Clone for UiCollectionLayoutListConfigurationContentHuggingElements {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCollectionLayoutListConfigurationContentHuggingElements {
    /// `UIKit.UICollectionLayoutListConfiguration.ContentHuggingElements.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutListConfiguration.ContentHuggingElements.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: isize,
    ) -> UiCollectionLayoutListConfigurationContentHuggingElements {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UICollectionLayoutListConfiguration.ContentHuggingElements.supplementaryHeader`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supplementaryHeader")
    )]
    pub fn supplementary_header(
        platform: Platform,
    ) -> UiCollectionLayoutListConfigurationContentHuggingElements {
        platform.never()
    }
}

/// `UIKit.UICollectionLayoutListConfiguration.FooterMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionLayoutListConfiguration.FooterMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionLayoutListConfigurationFooterMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "supplementary"))]
    Supplementary,
}

/// `UIKit.UICollectionLayoutListConfiguration.HeaderMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionLayoutListConfiguration.HeaderMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionLayoutListConfigurationHeaderMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "supplementary"))]
    Supplementary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "firstItemInSection"))]
    FirstItemInSection,
}

/// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollectionLayoutSectionOrthogonalScrollingBehavior(pub isize);
