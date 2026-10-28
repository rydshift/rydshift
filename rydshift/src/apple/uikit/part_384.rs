// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// Sets `UIKit.UIView.semanticContentAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "semanticContentAttribute", set)
    )]
    pub fn set_semantic_content_attribute(&self, value: UiSemanticContentAttribute) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.userInterfaceLayoutDirection(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "userInterfaceLayoutDirection(for:)")
    )]
    pub fn user_interface_layout_direction_for(
        main: MainThread,
        attribute: UiSemanticContentAttribute,
    ) -> UiUserInterfaceLayoutDirection {
        let _ = attribute;
        main.never()
    }

    /// `UIKit.UIView.userInterfaceLayoutDirection(for:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "userInterfaceLayoutDirection(for:relativeTo:)")
    )]
    pub fn user_interface_layout_direction_for_relative_to(
        main: MainThread,
        semantic_content_attribute: UiSemanticContentAttribute,
        layout_direction: UiUserInterfaceLayoutDirection,
    ) -> UiUserInterfaceLayoutDirection {
        let _ = (semantic_content_attribute, layout_direction);
        main.never()
    }

    /// `UIKit.UIView.effectiveUserInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "effectiveUserInterfaceLayoutDirection")
    )]
    pub fn effective_user_interface_layout_direction(&self) -> UiUserInterfaceLayoutDirection {
        match self.absent {}
    }

    /// `UIKit.UIView.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame", set))]
    pub fn set_frame(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds", set))]
    pub fn set_bounds(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "center"))]
    pub fn center(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "center", set))]
    pub fn set_center(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }
}

impl UiView {
    /// `UIKit.UIView.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform"))]
    pub fn transform(&self) -> CgAffineTransform {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform", set))]
    pub fn set_transform(&self, value: CgAffineTransform) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.contentScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentScaleFactor"))]
    pub fn content_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.contentScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentScaleFactor", set))]
    pub fn set_content_scale_factor(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.anchorPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchorPoint"))]
    pub fn anchor_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.anchorPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchorPoint", set))]
    pub fn set_anchor_point(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.isMultipleTouchEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMultipleTouchEnabled"))]
    pub fn is_multiple_touch_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.isMultipleTouchEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isMultipleTouchEnabled", set)
    )]
    pub fn set_is_multiple_touch_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.isExclusiveTouch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExclusiveTouch"))]
    pub fn is_exclusive_touch(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.isExclusiveTouch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExclusiveTouch", set))]
    pub fn set_is_exclusive_touch(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiView {
    /// `UIKit.UIView.hitTest(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hitTest(_:with:)"))]
    pub fn hit_test(&self, point: CgPoint, event: Option<&UiEvent>) -> Option<UiView> {
        let _ = (point, event);
        match self.absent {}
    }

    /// `UIKit.UIView.point(inside:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "point(inside:with:)"))]
    pub fn point(&self, point: CgPoint, event: Option<&UiEvent>) -> bool {
        let _ = (point, event);
        match self.absent {}
    }

    /// `UIKit.UIView.convert(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:to:)"))]
    pub fn convert_to_cg_point(&self, point: CgPoint, view: Option<&UiView>) -> CgPoint {
        let _ = (point, view);
        match self.absent {}
    }

    /// `UIKit.UIView.convert(_:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:from:)"))]
    pub fn convert_from_cg_point(&self, point: CgPoint, view: Option<&UiView>) -> CgPoint {
        let _ = (point, view);
        match self.absent {}
    }

    /// `UIKit.UIView.convert(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:to:)"))]
    pub fn convert_to_cg_rect(&self, rect: CgRect, view: Option<&UiView>) -> CgRect {
        let _ = (rect, view);
        match self.absent {}
    }

    /// `UIKit.UIView.convert(_:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:from:)"))]
    pub fn convert_from_cg_rect(&self, rect: CgRect, view: Option<&UiView>) -> CgRect {
        let _ = (rect, view);
        match self.absent {}
    }

    /// `UIKit.UIView.autoresizesSubviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoresizesSubviews"))]
    pub fn autoresizes_subviews(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.autoresizesSubviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoresizesSubviews", set))]
    pub fn set_autoresizes_subviews(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.autoresizingMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoresizingMask"))]
    pub fn autoresizing_mask(&self) -> UiViewAutoresizingMask {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.autoresizingMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoresizingMask", set))]
    pub fn set_autoresizing_mask(&self, value: &UiViewAutoresizingMask) {
        let _ = value;
        match self.absent {}
    }
}
