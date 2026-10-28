// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScrollView {
    /// `AppKit.NSScrollView.reflectScrolledClipView(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reflectScrolledClipView(_:)"))]
    pub fn reflect_scrolled_clip_view(&self, c_view: &NsClipView) {
        let _ = c_view;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.scrollWheel(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollWheel(with:)"))]
    pub fn scroll_wheel(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.scrollerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollerStyle"))]
    pub fn scroller_style(&self) -> NsScrollerStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.scrollerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollerStyle", set))]
    pub fn set_scroller_style(&self, value: NsScrollerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.scrollerKnobStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollerKnobStyle"))]
    pub fn scroller_knob_style(&self) -> NsScrollerKnobStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.scrollerKnobStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollerKnobStyle", set))]
    pub fn set_scroller_knob_style(&self, value: NsScrollerKnobStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.flashScrollers()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "flashScrollers()"))]
    pub fn flash_scrollers(&self) {
        match self.absent {}
    }

    /// `AppKit.NSScrollView.horizontalScrollElasticity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "horizontalScrollElasticity")
    )]
    pub fn horizontal_scroll_elasticity(&self) -> NsScrollViewElasticity {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.horizontalScrollElasticity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "horizontalScrollElasticity", set)
    )]
    pub fn set_horizontal_scroll_elasticity(&self, value: NsScrollViewElasticity) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.verticalScrollElasticity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalScrollElasticity"))]
    pub fn vertical_scroll_elasticity(&self) -> NsScrollViewElasticity {
        match self.absent {}
    }
}

impl NsScrollView {
    /// Sets `AppKit.NSScrollView.verticalScrollElasticity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "verticalScrollElasticity", set)
    )]
    pub fn set_vertical_scroll_elasticity(&self, value: NsScrollViewElasticity) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.usesPredominantAxisScrolling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesPredominantAxisScrolling")
    )]
    pub fn uses_predominant_axis_scrolling(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.usesPredominantAxisScrolling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesPredominantAxisScrolling", set)
    )]
    pub fn set_uses_predominant_axis_scrolling(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.allowsMagnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMagnification"))]
    pub fn allows_magnification(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.allowsMagnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMagnification", set))]
    pub fn set_allows_magnification(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.magnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnification"))]
    pub fn magnification(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.magnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnification", set))]
    pub fn set_magnification(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.maxMagnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxMagnification"))]
    pub fn max_magnification(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.maxMagnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxMagnification", set))]
    pub fn set_max_magnification(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.minMagnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minMagnification"))]
    pub fn min_magnification(&self) -> f64 {
        match self.absent {}
    }
}

impl NsScrollView {
    /// Sets `AppKit.NSScrollView.minMagnification`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minMagnification", set))]
    pub fn set_min_magnification(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.magnify(toFit:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "magnify(toFit:)"))]
    pub fn magnify(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.setMagnification(_:centeredAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setMagnification(_:centeredAt:)")
    )]
    pub fn set_magnification_centered_at(&self, magnification: f64, point: CgPoint) {
        let _ = (magnification, point);
        match self.absent {}
    }

    /// `AppKit.NSScrollView.addFloatingSubview(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addFloatingSubview(_:for:)"))]
    pub fn add_floating_subview(&self, view: &NsView, axis: NsEventGestureAxis) {
        let _ = (view, axis);
        match self.absent {}
    }

    /// `AppKit.NSScrollView.automaticallyAdjustsContentInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyAdjustsContentInsets")
    )]
    pub fn automatically_adjusts_content_insets(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.automaticallyAdjustsContentInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyAdjustsContentInsets", set)
    )]
    pub fn set_automatically_adjusts_content_insets(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets"))]
    pub fn content_insets(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets", set))]
    pub fn set_content_insets(&self, value: NsEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.scrollerInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollerInsets"))]
    pub fn scroller_insets(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.scrollerInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollerInsets", set))]
    pub fn set_scroller_insets(&self, value: NsEdgeInsets) {
        let _ = value;
        match self.absent {}
    }
}
