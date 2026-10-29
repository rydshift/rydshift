// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScrollView {
    /// Sets `AppKit.NSScrollView.verticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalScroller", set))]
    pub fn set_vertical_scroller(&self, value: Option<&NsScroller>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.horizontalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalScroller"))]
    pub fn horizontal_scroller(&self) -> Option<NsScroller> {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.horizontalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalScroller", set))]
    pub fn set_horizontal_scroller(&self, value: Option<&NsScroller>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.autohidesScrollers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autohidesScrollers"))]
    pub fn autohides_scrollers(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.autohidesScrollers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autohidesScrollers", set))]
    pub fn set_autohides_scrollers(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.horizontalLineScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalLineScroll"))]
    pub fn horizontal_line_scroll(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.horizontalLineScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalLineScroll", set))]
    pub fn set_horizontal_line_scroll(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.verticalLineScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalLineScroll"))]
    pub fn vertical_line_scroll(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.verticalLineScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalLineScroll", set))]
    pub fn set_vertical_line_scroll(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.lineScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineScroll"))]
    pub fn line_scroll(&self) -> f64 {
        match self.absent {}
    }
}

impl NsScrollView {
    /// Sets `AppKit.NSScrollView.lineScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineScroll", set))]
    pub fn set_line_scroll(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.horizontalPageScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalPageScroll"))]
    pub fn horizontal_page_scroll(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.horizontalPageScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalPageScroll", set))]
    pub fn set_horizontal_page_scroll(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.verticalPageScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalPageScroll"))]
    pub fn vertical_page_scroll(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.verticalPageScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalPageScroll", set))]
    pub fn set_vertical_page_scroll(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.pageScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pageScroll"))]
    pub fn page_scroll(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.pageScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pageScroll", set))]
    pub fn set_page_scroll(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.scrollsDynamically`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollsDynamically"))]
    pub fn scrolls_dynamically(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.scrollsDynamically`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollsDynamically", set))]
    pub fn set_scrolls_dynamically(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.tile()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tile()"))]
    pub fn tile(&self) {
        match self.absent {}
    }
}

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
