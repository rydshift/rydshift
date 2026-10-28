// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// `UIKit.UIView.layoutIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutIfNeeded()"))]
    pub fn layout_if_needed(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.layoutSubviews()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutSubviews()"))]
    pub fn layout_subviews(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.layoutMargins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutMargins"))]
    pub fn layout_margins(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.layoutMargins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutMargins", set))]
    pub fn set_layout_margins(&self, value: UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.directionalLayoutMargins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "directionalLayoutMargins"))]
    pub fn directional_layout_margins(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.directionalLayoutMargins`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "directionalLayoutMargins", set)
    )]
    pub fn set_directional_layout_margins(&self, value: NsDirectionalEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.preservesSuperviewLayoutMargins`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preservesSuperviewLayoutMargins")
    )]
    pub fn preserves_superview_layout_margins(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.preservesSuperviewLayoutMargins`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preservesSuperviewLayoutMargins", set)
    )]
    pub fn set_preserves_superview_layout_margins(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.insetsLayoutMarginsFromSafeArea`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "insetsLayoutMarginsFromSafeArea")
    )]
    pub fn insets_layout_margins_from_safe_area(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.insetsLayoutMarginsFromSafeArea`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "insetsLayoutMarginsFromSafeArea", set)
    )]
    pub fn set_insets_layout_margins_from_safe_area(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiView {
    /// `UIKit.UIView.layoutMarginsDidChange()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutMarginsDidChange()"))]
    pub fn layout_margins_did_change(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.safeAreaInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "safeAreaInsets"))]
    pub fn safe_area_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// `UIKit.UIView.safeAreaInsetsDidChange()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "safeAreaInsetsDidChange()"))]
    pub fn safe_area_insets_did_change(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.layoutMarginsGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutMarginsGuide"))]
    pub fn layout_margins_guide(&self) -> UiLayoutGuide {
        match self.absent {}
    }

    /// `UIKit.UIView.readableContentGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "readableContentGuide"))]
    pub fn readable_content_guide(&self) -> UiLayoutGuide {
        match self.absent {}
    }

    /// `UIKit.UIView.safeAreaLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "safeAreaLayoutGuide"))]
    pub fn safe_area_layout_guide(&self) -> UiLayoutGuide {
        match self.absent {}
    }

    /// `UIKit.UIView.keyboardLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardLayoutGuide"))]
    pub fn keyboard_layout_guide(&self) -> UiKeyboardLayoutGuide {
        match self.absent {}
    }

    /// `UIKit.UIView.draw(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:)"))]
    pub fn draw(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UIView.setNeedsDisplay()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsDisplay()"))]
    pub fn set_needs_display(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.setNeedsDisplay(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsDisplay(_:)"))]
    pub fn set_needs_display_cg_rect(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }
}

impl UiView {
    /// `UIKit.UIView.clipsToBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clipsToBounds"))]
    pub fn clips_to_bounds(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.clipsToBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clipsToBounds", set))]
    pub fn set_clips_to_bounds(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha"))]
    pub fn alpha(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha", set))]
    pub fn set_alpha(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque"))]
    pub fn is_opaque(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque", set))]
    pub fn set_is_opaque(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.clearsContextBeforeDrawing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsContextBeforeDrawing")
    )]
    pub fn clears_context_before_drawing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.clearsContextBeforeDrawing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsContextBeforeDrawing", set)
    )]
    pub fn set_clears_context_before_drawing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
