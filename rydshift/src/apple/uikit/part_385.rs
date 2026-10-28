// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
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
}

impl UiView {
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
}

impl UiView {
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
    pub fn set_layout_margins(&self, value: &UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.directionalLayoutMargins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "directionalLayoutMargins"))]
    pub fn directional_layout_margins(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }
}
