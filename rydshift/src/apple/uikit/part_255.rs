// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiScrollView {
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
}

impl UiScrollView {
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

    /// `UIKit.UIScrollView.scrollsToTop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollsToTop"))]
    pub fn scrolls_to_top(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.scrollsToTop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollsToTop", set))]
    pub fn set_scrolls_to_top(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.stopScrollingAndZooming()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopScrollingAndZooming()"))]
    pub fn stop_scrolling_and_zooming(&self) {
        match self.absent {}
    }
}

impl UiScrollView {
    /// `UIKit.UIScrollView.panGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "panGestureRecognizer"))]
    pub fn pan_gesture_recognizer(&self) -> UiPanGestureRecognizer {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.pinchGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pinchGestureRecognizer"))]
    pub fn pinch_gesture_recognizer(&self) -> Option<UiPinchGestureRecognizer> {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.directionalPressGestureRecognizer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "directionalPressGestureRecognizer")
    )]
    pub fn directional_press_gesture_recognizer(&self) -> UiGestureRecognizer {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.keyboardDismissMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardDismissMode"))]
    pub fn keyboard_dismiss_mode(&self) -> UiScrollViewKeyboardDismissMode {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.keyboardDismissMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardDismissMode", set))]
    pub fn set_keyboard_dismiss_mode(&self, value: UiScrollViewKeyboardDismissMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.refreshControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "refreshControl"))]
    pub fn refresh_control(&self) -> Option<UiRefreshControl> {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.refreshControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "refreshControl", set))]
    pub fn set_refresh_control(&self, value: Option<&UiRefreshControl>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.allowsKeyboardScrolling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsKeyboardScrolling"))]
    pub fn allows_keyboard_scrolling(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.allowsKeyboardScrolling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsKeyboardScrolling", set)
    )]
    pub fn set_allows_keyboard_scrolling(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiScrollView {
        let _ = frame;
        main.never()
    }
}

impl UiScrollView {
    /// `UIKit.UIScrollView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiScrollView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIScrollView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiScrollView {
        main.never()
    }
}
