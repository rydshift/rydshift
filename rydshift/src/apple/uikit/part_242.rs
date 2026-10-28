// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiListContentView {
    /// `UIKit.UIListContentView.init(configuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(configuration:)"))]
    pub fn with_configuration(
        main: MainThread,
        configuration: &UiListContentConfiguration,
    ) -> UiListContentView {
        let _ = configuration;
        main.never()
    }

    /// `UIKit.UIListContentView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiListContentView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIListContentView.textLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutGuide"))]
    pub fn text_layout_guide(&self) -> Option<UiLayoutGuide> {
        match self.absent {}
    }

    /// `UIKit.UIListContentView.secondaryTextLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryTextLayoutGuide"))]
    pub fn secondary_text_layout_guide(&self) -> Option<UiLayoutGuide> {
        match self.absent {}
    }

    /// `UIKit.UIListContentView.imageLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageLayoutGuide"))]
    pub fn image_layout_guide(&self) -> Option<UiLayoutGuide> {
        match self.absent {}
    }
}

/// `UIKit.UIListEnvironment`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIListEnvironment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiListEnvironment(pub isize);

impl UiListEnvironment {
    /// `UIKit.UIListEnvironment.unspecified`.
    pub const UNSPECIFIED: UiListEnvironment = UiListEnvironment(0);

    /// `UIKit.UIListEnvironment.none`.
    pub const NONE: UiListEnvironment = UiListEnvironment(1);

    /// `UIKit.UIListEnvironment.plain`.
    pub const PLAIN: UiListEnvironment = UiListEnvironment(2);

    /// `UIKit.UIListEnvironment.grouped`.
    pub const GROUPED: UiListEnvironment = UiListEnvironment(3);

    /// `UIKit.UIListEnvironment.insetGrouped`.
    pub const INSET_GROUPED: UiListEnvironment = UiListEnvironment(4);

    /// `UIKit.UIListEnvironment.sidebar`.
    pub const SIDEBAR: UiListEnvironment = UiListEnvironment(5);

    /// `UIKit.UIListEnvironment.sidebarPlain`.
    pub const SIDEBAR_PLAIN: UiListEnvironment = UiListEnvironment(6);
}

/// `UIKit.UIListSeparatorConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIListSeparatorConfiguration")
)]
pub struct UiListSeparatorConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiListSeparatorConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiListSeparatorConfiguration {
    /// `UIKit.UIListSeparatorConfiguration.topSeparatorVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topSeparatorVisibility"))]
    pub fn top_separator_visibility(&self) -> UiListSeparatorConfigurationVisibility {
        match self.absent {}
    }

    /// Sets `UIKit.UIListSeparatorConfiguration.topSeparatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "topSeparatorVisibility", set)
    )]
    pub fn set_top_separator_visibility(&mut self, value: UiListSeparatorConfigurationVisibility) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.bottomSeparatorVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomSeparatorVisibility"))]
    pub fn bottom_separator_visibility(&self) -> UiListSeparatorConfigurationVisibility {
        match self.absent {}
    }

    /// Sets `UIKit.UIListSeparatorConfiguration.bottomSeparatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "bottomSeparatorVisibility", set)
    )]
    pub fn set_bottom_separator_visibility(
        &mut self,
        value: UiListSeparatorConfigurationVisibility,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.automaticInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automaticInsets"))]
    pub fn automatic_insets(platform: Platform) -> NsDirectionalEdgeInsets {
        platform.never()
    }

    /// `UIKit.UIListSeparatorConfiguration.topSeparatorInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topSeparatorInsets"))]
    pub fn top_separator_insets(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIListSeparatorConfiguration.topSeparatorInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topSeparatorInsets", set))]
    pub fn set_top_separator_insets(&mut self, value: NsDirectionalEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.bottomSeparatorInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomSeparatorInsets"))]
    pub fn bottom_separator_insets(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIListSeparatorConfiguration.bottomSeparatorInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "bottomSeparatorInsets", set)
    )]
    pub fn set_bottom_separator_insets(&mut self, value: NsDirectionalEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> UiColor {
        match self.absent {}
    }
}

impl UiListSeparatorConfiguration {
    /// Sets `UIKit.UIListSeparatorConfiguration.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&mut self, value: &UiColor) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.multipleSelectionColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "multipleSelectionColor"))]
    pub fn multiple_selection_color(&self) -> UiColor {
        match self.absent {}
    }

    /// Sets `UIKit.UIListSeparatorConfiguration.multipleSelectionColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "multipleSelectionColor", set)
    )]
    pub fn set_multiple_selection_color(&mut self, value: &UiColor) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.visualEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visualEffect"))]
    pub fn visual_effect(&self) -> Option<UiVisualEffect> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListSeparatorConfiguration.visualEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visualEffect", set))]
    pub fn set_visual_effect(&mut self, value: Option<&UiVisualEffect>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.init(listAppearance:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(listAppearance:)"))]
    pub fn with_list_appearance(
        platform: Platform,
        list_appearance: UiCollectionLayoutListConfigurationAppearance,
    ) -> UiListSeparatorConfiguration {
        let _ = list_appearance;
        platform.never()
    }

    /// `UIKit.UIListSeparatorConfiguration.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}
