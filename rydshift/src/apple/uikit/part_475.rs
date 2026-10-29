// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// `UIKit.UIView.didMoveToSuperview()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMoveToSuperview()"))]
    pub fn did_move_to_superview(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.willMove(toWindow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(toWindow:)"))]
    pub fn will_move_to_window(&self, new_window: Option<&UiWindow>) {
        let _ = new_window;
        match self.absent {}
    }

    /// `UIKit.UIView.didMoveToWindow()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMoveToWindow()"))]
    pub fn did_move_to_window(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.isDescendant(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDescendant(of:)"))]
    pub fn is_descendant(&self, view: &UiView) -> bool {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIView.viewWithTag(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWithTag(_:)"))]
    pub fn view_with_tag(&self, tag: isize) -> Option<UiView> {
        let _ = tag;
        match self.absent {}
    }

    /// `UIKit.UIView.setNeedsUpdateProperties()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setNeedsUpdateProperties()",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_needs_update_properties(&self, since: SinceIos26_0Catalyst26_0) {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIView.updateProperties()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "updateProperties()",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn update_properties(&self, since: SinceIos26_0Catalyst26_0) {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIView.updatePropertiesIfNeeded()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "updatePropertiesIfNeeded()",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn update_properties_if_needed(&self, since: SinceIos26_0Catalyst26_0) {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIView.setNeedsLayout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsLayout()"))]
    pub fn set_needs_layout(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.layoutIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutIfNeeded()"))]
    pub fn layout_if_needed(&self) {
        match self.absent {}
    }
}

impl UiView {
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

    /// `UIKit.UIView.layoutMarginsDidChange()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutMarginsDidChange()"))]
    pub fn layout_margins_did_change(&self) {
        match self.absent {}
    }
}

impl UiView {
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

    /// `UIKit.UIView.clipsToBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clipsToBounds"))]
    pub fn clips_to_bounds(&self) -> bool {
        match self.absent {}
    }
}
