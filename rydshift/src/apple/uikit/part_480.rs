// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// `UIKit.UIView.maximumContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumContentSizeCategory")
    )]
    pub fn maximum_content_size_category(&self) -> Option<UiContentSizeCategory> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.maximumContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumContentSizeCategory", set)
    )]
    pub fn set_maximum_content_size_category(&self, value: Option<&UiContentSizeCategory>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.appliedContentSizeCategoryLimitsDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "appliedContentSizeCategoryLimitsDescription")
    )]
    pub fn applied_content_size_category_limits_description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIView.updateTraitsIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateTraitsIfNeeded()"))]
    pub fn update_traits_if_needed(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.effectiveRadius(corner:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "effectiveRadius(corner:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn effective_radius(&self, since: SinceIos26_0Catalyst26_0, corner: UiRectCorner) -> f64 {
        let _ = (since, corner);
        match self.absent {}
    }

    /// `UIKit.UIView.noIntrinsicMetric`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "noIntrinsicMetric"))]
    pub fn no_intrinsic_metric(main: MainThread) -> f64 {
        main.never()
    }

    /// `UIKit.UIView.layoutFittingCompressedSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "layoutFittingCompressedSize")
    )]
    pub fn layout_fitting_compressed_size(main: MainThread) -> CgSize {
        main.never()
    }

    /// `UIKit.UIView.layoutFittingExpandedSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "layoutFittingExpandedSize")
    )]
    pub fn layout_fitting_expanded_size(main: MainThread) -> CgSize {
        main.never()
    }

    /// `UIKit.UIView.viewPrintFormatter()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewPrintFormatter()"))]
    pub fn view_print_formatter(&self) -> UiViewPrintFormatter {
        match self.absent {}
    }

    /// `UIKit.UIView.draw(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:for:)"))]
    pub fn draw_for(&self, rect: CgRect, formatter: &UiViewPrintFormatter) {
        let _ = (rect, formatter);
        match self.absent {}
    }
}

impl UiView {
    /// `UIKit.UIView.accessibilityIgnoresInvertColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIgnoresInvertColors")
    )]
    pub fn accessibility_ignores_invert_colors(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.accessibilityIgnoresInvertColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIgnoresInvertColors", set)
    )]
    pub fn set_accessibility_ignores_invert_colors(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.hoverStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hoverStyle"))]
    pub fn hover_style(&self) -> Option<UiHoverStyle> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.hoverStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hoverStyle", set))]
    pub fn set_hover_style(&self, value: Option<&UiHoverStyle>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.accessibilityIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityIdentifier"))]
    pub fn accessibility_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.accessibilityIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIdentifier", set)
    )]
    pub fn set_accessibility_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.appearance()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "appearance()"))]
    pub fn appearance(main: MainThread) -> UiView {
        main.never()
    }

    /// `UIKit.UIView.appearance(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "appearance(for:)"))]
    pub fn appearance_for(main: MainThread, trait_: &UiTraitCollection) -> UiView {
        let _ = trait_;
        main.never()
    }

    /// `UIKit.UIView.collisionBoundsType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collisionBoundsType"))]
    pub fn collision_bounds_type(&self) -> UiDynamicItemCollisionBoundsType {
        match self.absent {}
    }

    /// `UIKit.UIView.collisionBoundingPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collisionBoundingPath"))]
    pub fn collision_bounding_path(&self) -> UiBezierPath {
        match self.absent {}
    }
}

impl UiView {
    /// `UIKit.UIView.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, environment: &AnyUiFocusEnvironment) -> bool {
        let _ = environment;
        match self.absent {}
    }

    /// `UIKit.UIView.preferredFocusEnvironments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredFocusEnvironments")
    )]
    pub fn preferred_focus_environments(&self) -> Vec<AnyUiFocusEnvironment> {
        match self.absent {}
    }

    /// `UIKit.UIView.parentFocusEnvironment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parentFocusEnvironment"))]
    pub fn parent_focus_environment(&self) -> Option<AnyUiFocusEnvironment> {
        match self.absent {}
    }

    /// `UIKit.UIView.focusItemContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusItemContainer"))]
    pub fn focus_item_container(&self) -> Option<AnyUiFocusItemContainer> {
        match self.absent {}
    }

    /// `UIKit.UIView.setNeedsFocusUpdate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsFocusUpdate()"))]
    pub fn set_needs_focus_update(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.updateFocusIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateFocusIfNeeded()"))]
    pub fn update_focus_if_needed(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.shouldUpdateFocus(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shouldUpdateFocus(in:)"))]
    pub fn should_update_focus(&self, context: &UiFocusUpdateContext) -> bool {
        let _ = context;
        match self.absent {}
    }

    /// `UIKit.UIView.didUpdateFocus(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didUpdateFocus(in:with:)"))]
    pub fn did_update_focus(
        &self,
        context: &UiFocusUpdateContext,
        coordinator: &UiFocusAnimationCoordinator,
    ) {
        let _ = (context, coordinator);
        match self.absent {}
    }

    /// `UIKit.UIView.focusItemDeferralMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusItemDeferralMode"))]
    pub fn focus_item_deferral_mode(&self) -> UiFocusItemDeferralMode {
        match self.absent {}
    }

    /// `UIKit.UIView.isTransparentFocusItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTransparentFocusItem"))]
    pub fn is_transparent_focus_item(&self) -> bool {
        match self.absent {}
    }
}
