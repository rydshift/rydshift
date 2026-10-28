// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScrollView {
    /// `AppKit.NSScrollView.borderType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderType"))]
    pub fn border_type(&self) -> NsBorderType {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.borderType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderType", set))]
    pub fn set_border_type(&self, value: NsBorderType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.hasVerticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalScroller"))]
    pub fn has_vertical_scroller(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.hasVerticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalScroller", set))]
    pub fn set_has_vertical_scroller(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.hasHorizontalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasHorizontalScroller"))]
    pub fn has_horizontal_scroller(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.hasHorizontalScroller`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hasHorizontalScroller", set)
    )]
    pub fn set_has_horizontal_scroller(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsScrollView {
    /// `AppKit.NSScrollView.verticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalScroller"))]
    pub fn vertical_scroller(&self) -> Option<NsScroller> {
        match self.absent {}
    }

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
}

impl NsScrollView {
    /// `AppKit.NSScrollView.lineScroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineScroll"))]
    pub fn line_scroll(&self) -> f64 {
        match self.absent {}
    }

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
}
