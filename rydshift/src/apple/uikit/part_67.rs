// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBarButtonItem {
    /// `UIKit.UIBarButtonItem.sharesBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "sharesBackground",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn shares_background(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.sharesBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "sharesBackground",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_shares_background(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.identifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "identifier", available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn identifier(&self, since: SinceIos26_0Catalyst26_0) -> Option<String> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.identifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "identifier",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_identifier(&self, since: SinceIos26_0Catalyst26_0, value: Option<&str>) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.creatingFixedGroup()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "creatingFixedGroup()"))]
    pub fn creating_fixed_group(&self) -> UiBarButtonItemGroup {
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.creatingMovableGroup(customizationIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "creatingMovableGroup(customizationIdentifier:)")
    )]
    pub fn creating_movable_group(&self, customization_identifier: &str) -> UiBarButtonItemGroup {
        let _ = customization_identifier;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.setBackgroundImage(_:for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackgroundImage(_:for:barMetrics:)")
    )]
    pub fn set_background_image(
        &self,
        background_image: Option<&UiImage>,
        state: &UiControlState,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (background_image, state, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.backgroundImage(for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backgroundImage(for:barMetrics:)")
    )]
    pub fn background_image(
        &self,
        state: &UiControlState,
        bar_metrics: UiBarMetrics,
    ) -> Option<UiImage> {
        let _ = (state, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiBarButtonItem {
    /// `UIKit.UIBarButtonItem.setBackgroundVerticalPositionAdjustment(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackgroundVerticalPositionAdjustment(_:for:)")
    )]
    pub fn set_background_vertical_position_adjustment(
        &self,
        adjustment: f64,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (adjustment, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.backgroundVerticalPositionAdjustment(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backgroundVerticalPositionAdjustment(for:)")
    )]
    pub fn background_vertical_position_adjustment(&self, bar_metrics: UiBarMetrics) -> f64 {
        let _ = bar_metrics;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.setTitlePositionAdjustment(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setTitlePositionAdjustment(_:for:)")
    )]
    pub fn set_title_position_adjustment(&self, adjustment: &UiOffset, bar_metrics: UiBarMetrics) {
        let _ = (adjustment, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.titlePositionAdjustment(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "titlePositionAdjustment(for:)")
    )]
    pub fn title_position_adjustment(&self, bar_metrics: UiBarMetrics) -> UiOffset {
        let _ = bar_metrics;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.setBackButtonBackgroundImage(_:for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackButtonBackgroundImage(_:for:barMetrics:)")
    )]
    pub fn set_back_button_background_image(
        &self,
        background_image: Option<&UiImage>,
        state: &UiControlState,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (background_image, state, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.backButtonBackgroundImage(for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backButtonBackgroundImage(for:barMetrics:)")
    )]
    pub fn back_button_background_image(
        &self,
        state: &UiControlState,
        bar_metrics: UiBarMetrics,
    ) -> Option<UiImage> {
        let _ = (state, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.setBackButtonTitlePositionAdjustment(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackButtonTitlePositionAdjustment(_:for:)")
    )]
    pub fn set_back_button_title_position_adjustment(
        &self,
        adjustment: &UiOffset,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (adjustment, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.backButtonTitlePositionAdjustment(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backButtonTitlePositionAdjustment(for:)")
    )]
    pub fn back_button_title_position_adjustment(&self, bar_metrics: UiBarMetrics) -> UiOffset {
        let _ = bar_metrics;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.setBackButtonBackgroundVerticalPositionAdjustment(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackButtonBackgroundVerticalPositionAdjustment(_:for:)")
    )]
    pub fn set_back_button_background_vertical_position_adjustment(
        &self,
        adjustment: f64,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (adjustment, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.backButtonBackgroundVerticalPositionAdjustment(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backButtonBackgroundVerticalPositionAdjustment(for:)")
    )]
    pub fn back_button_background_vertical_position_adjustment(
        &self,
        bar_metrics: UiBarMetrics,
    ) -> f64 {
        let _ = bar_metrics;
        match self.absent {}
    }
}
