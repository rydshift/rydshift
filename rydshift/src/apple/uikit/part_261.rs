// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiNavigationBar {
    /// Sets `UIKit.UINavigationBar.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.barTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barTintColor"))]
    pub fn bar_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.barTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barTintColor", set))]
    pub fn set_bar_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.setBackgroundImage(_:for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackgroundImage(_:for:barMetrics:)")
    )]
    pub fn set_background_image_for_bar_metrics(
        &self,
        background_image: Option<&UiImage>,
        bar_position: UiBarPosition,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (background_image, bar_position, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.backgroundImage(for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backgroundImage(for:barMetrics:)")
    )]
    pub fn background_image_for_bar_metrics(
        &self,
        bar_position: UiBarPosition,
        bar_metrics: UiBarMetrics,
    ) -> Option<UiImage> {
        let _ = (bar_position, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.setBackgroundImage(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setBackgroundImage(_:for:)"))]
    pub fn set_background_image_for(
        &self,
        background_image: Option<&UiImage>,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (background_image, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.backgroundImage(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "backgroundImage(for:)"))]
    pub fn background_image_for(&self, bar_metrics: UiBarMetrics) -> Option<UiImage> {
        let _ = bar_metrics;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.shadowImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowImage"))]
    pub fn shadow_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.shadowImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowImage", set))]
    pub fn set_shadow_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.setTitleVerticalPositionAdjustment(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setTitleVerticalPositionAdjustment(_:for:)")
    )]
    pub fn set_title_vertical_position_adjustment(
        &self,
        adjustment: f64,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (adjustment, bar_metrics);
        match self.absent {}
    }
}

impl UiNavigationBar {
    /// `UIKit.UINavigationBar.titleVerticalPositionAdjustment(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "titleVerticalPositionAdjustment(for:)")
    )]
    pub fn title_vertical_position_adjustment(&self, bar_metrics: UiBarMetrics) -> f64 {
        let _ = bar_metrics;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.backIndicatorImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backIndicatorImage"))]
    pub fn back_indicator_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.backIndicatorImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backIndicatorImage", set))]
    pub fn set_back_indicator_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.backIndicatorTransitionMaskImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backIndicatorTransitionMaskImage")
    )]
    pub fn back_indicator_transition_mask_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.backIndicatorTransitionMaskImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backIndicatorTransitionMaskImage", set)
    )]
    pub fn set_back_indicator_transition_mask_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.standardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardAppearance"))]
    pub fn standard_appearance(&self) -> UiNavigationBarAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.standardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardAppearance", set))]
    pub fn set_standard_appearance(&self, value: &UiNavigationBarAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.compactAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compactAppearance"))]
    pub fn compact_appearance(&self) -> Option<UiNavigationBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.compactAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compactAppearance", set))]
    pub fn set_compact_appearance(&self, value: Option<&UiNavigationBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.scrollEdgeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollEdgeAppearance"))]
    pub fn scroll_edge_appearance(&self) -> Option<UiNavigationBarAppearance> {
        match self.absent {}
    }
}

impl UiNavigationBar {
    /// Sets `UIKit.UINavigationBar.scrollEdgeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollEdgeAppearance", set))]
    pub fn set_scroll_edge_appearance(&self, value: Option<&UiNavigationBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.compactScrollEdgeAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "compactScrollEdgeAppearance")
    )]
    pub fn compact_scroll_edge_appearance(&self) -> Option<UiNavigationBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationBar.compactScrollEdgeAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "compactScrollEdgeAppearance", set)
    )]
    pub fn set_compact_scroll_edge_appearance(&self, value: Option<&UiNavigationBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationBar.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiNavigationBar {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UINavigationBar.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiNavigationBar> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UINavigationBar.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiNavigationBar {
        main.never()
    }

    /// `UIKit.UINavigationBar.barPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barPosition"))]
    pub fn bar_position(&self) -> UiBarPosition {
        match self.absent {}
    }
}
