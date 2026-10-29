// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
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
}

impl UiView {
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
    pub fn set_autoresizing_mask(&self, value: UiViewAutoresizingMask) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.sizeThatFits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeThatFits(_:)"))]
    pub fn size_that_fits(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `UIKit.UIView.sizeToFit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeToFit()"))]
    pub fn size_to_fit(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.superview`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "superview"))]
    pub fn superview(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIView.subviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subviews"))]
    pub fn subviews(&self) -> Vec<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIView.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "window"))]
    pub fn window(&self) -> Option<UiWindow> {
        match self.absent {}
    }

    /// `UIKit.UIView.removeFromSuperview()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeFromSuperview()"))]
    pub fn remove_from_superview(&self) {
        match self.absent {}
    }
}

impl UiView {
    /// `UIKit.UIView.insertSubview(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertSubview(_:at:)"))]
    pub fn insert_subview_at(&self, view: &UiView, index: isize) {
        let _ = (view, index);
        match self.absent {}
    }

    /// `UIKit.UIView.exchangeSubview(at:withSubviewAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "exchangeSubview(at:withSubviewAt:)")
    )]
    pub fn exchange_subview(&self, index_1: isize, index_2: isize) {
        let _ = (index_1, index_2);
        match self.absent {}
    }

    /// `UIKit.UIView.addSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addSubview(_:)"))]
    pub fn add_subview(&self, view: &UiView) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIView.insertSubview(_:belowSubview:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertSubview(_:belowSubview:)")
    )]
    pub fn insert_subview_below_subview(&self, view: &UiView, sibling_subview: &UiView) {
        let _ = (view, sibling_subview);
        match self.absent {}
    }

    /// `UIKit.UIView.insertSubview(_:aboveSubview:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertSubview(_:aboveSubview:)")
    )]
    pub fn insert_subview_above_subview(&self, view: &UiView, sibling_subview: &UiView) {
        let _ = (view, sibling_subview);
        match self.absent {}
    }

    /// `UIKit.UIView.bringSubviewToFront(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bringSubviewToFront(_:)"))]
    pub fn bring_subview_to_front(&self, view: &UiView) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIView.sendSubviewToBack(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendSubviewToBack(_:)"))]
    pub fn send_subview_to_back(&self, view: &UiView) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIView.didAddSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didAddSubview(_:)"))]
    pub fn did_add_subview(&self, subview: &UiView) {
        let _ = subview;
        match self.absent {}
    }

    /// `UIKit.UIView.willRemoveSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willRemoveSubview(_:)"))]
    pub fn will_remove_subview(&self, subview: &UiView) {
        let _ = subview;
        match self.absent {}
    }

    /// `UIKit.UIView.willMove(toSuperview:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(toSuperview:)"))]
    pub fn will_move_to_superview(&self, new_superview: Option<&UiView>) {
        let _ = new_superview;
        match self.absent {}
    }
}
