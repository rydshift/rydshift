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

    /// `UIKit.UIListContentView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiListContentView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIListContentView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiListContentView {
        main.never()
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
