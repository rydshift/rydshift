// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiScrollView {
    /// `UIKit.UIScrollView.decelerationRate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decelerationRate"))]
    pub fn deceleration_rate(&self) -> UiScrollViewDecelerationRate {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.decelerationRate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decelerationRate", set))]
    pub fn set_deceleration_rate(&self, value: &UiScrollViewDecelerationRate) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.indexDisplayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexDisplayMode"))]
    pub fn index_display_mode(&self) -> UiScrollViewIndexDisplayMode {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.indexDisplayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexDisplayMode", set))]
    pub fn set_index_display_mode(&self, value: UiScrollViewIndexDisplayMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.setContentOffset(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setContentOffset(_:animated:)")
    )]
    pub fn set_content_offset_animated(&self, content_offset: CgPoint, animated: bool) {
        let _ = (content_offset, animated);
        match self.absent {}
    }

    /// `UIKit.UIScrollView.scrollRectToVisible(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollRectToVisible(_:animated:)")
    )]
    pub fn scroll_rect_to_visible(&self, rect: CgRect, animated: bool) {
        let _ = (rect, animated);
        match self.absent {}
    }

    /// `UIKit.UIScrollView.flashScrollIndicators()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "flashScrollIndicators()"))]
    pub fn flash_scroll_indicators(&self) {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.withScrollIndicatorsShown(forContentOffsetChanges:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "withScrollIndicatorsShown(forContentOffsetChanges:)",
            callback = "during"
        )
    )]
    pub fn with_scroll_indicators_shown(&self, changes: Box<dyn FnMut()>) {
        let _ = changes;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.isTracking`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTracking"))]
    pub fn is_tracking(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.isDragging`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDragging"))]
    pub fn is_dragging(&self) -> bool {
        match self.absent {}
    }
}

impl UiScrollView {
    /// `UIKit.UIScrollView.isDecelerating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDecelerating"))]
    pub fn is_decelerating(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.isScrollAnimating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isScrollAnimating"))]
    pub fn is_scroll_animating(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.delaysContentTouches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delaysContentTouches"))]
    pub fn delays_content_touches(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.delaysContentTouches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delaysContentTouches", set))]
    pub fn set_delays_content_touches(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.canCancelContentTouches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canCancelContentTouches"))]
    pub fn can_cancel_content_touches(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.canCancelContentTouches`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canCancelContentTouches", set)
    )]
    pub fn set_can_cancel_content_touches(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.touchesShouldCancel(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesShouldCancel(in:)"))]
    pub fn touches_should_cancel(&self, view: &UiView) -> bool {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.minimumZoomScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumZoomScale"))]
    pub fn minimum_zoom_scale(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.minimumZoomScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumZoomScale", set))]
    pub fn set_minimum_zoom_scale(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.maximumZoomScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumZoomScale"))]
    pub fn maximum_zoom_scale(&self) -> f64 {
        match self.absent {}
    }
}

impl UiScrollView {
    /// Sets `UIKit.UIScrollView.maximumZoomScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumZoomScale", set))]
    pub fn set_maximum_zoom_scale(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.zoomScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zoomScale"))]
    pub fn zoom_scale(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.zoomScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zoomScale", set))]
    pub fn set_zoom_scale(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.setZoomScale(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setZoomScale(_:animated:)"))]
    pub fn set_zoom_scale_animated(&self, scale: f64, animated: bool) {
        let _ = (scale, animated);
        match self.absent {}
    }

    /// `UIKit.UIScrollView.zoom(to:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "zoom(to:animated:)"))]
    pub fn zoom(&self, rect: CgRect, animated: bool) {
        let _ = (rect, animated);
        match self.absent {}
    }

    /// `UIKit.UIScrollView.bouncesZoom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bouncesZoom"))]
    pub fn bounces_zoom(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.bouncesZoom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bouncesZoom", set))]
    pub fn set_bounces_zoom(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.isZooming`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isZooming"))]
    pub fn is_zooming(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.isZoomBouncing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isZoomBouncing"))]
    pub fn is_zoom_bouncing(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.isZoomAnimating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isZoomAnimating"))]
    pub fn is_zoom_animating(&self) -> bool {
        match self.absent {}
    }
}
