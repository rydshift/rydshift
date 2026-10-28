// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiScrollView {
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
}

impl UiScrollView {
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

    /// `UIKit.UIScrollView.visibleSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleSize"))]
    pub fn visible_size(&self) -> CgSize {
        match self.absent {}
    }
}

/// `any UIKit.UIScrollViewAccessibilityDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIScrollViewAccessibilityDelegate", main_actor)
)]
pub struct AnyUiScrollViewAccessibilityDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiScrollViewAccessibilityDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiScrollViewAccessibilityDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiScrollViewAccessibilityDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiScrollViewAccessibilityDelegate {
    /// An object that conforms to `UIKit.UIScrollViewAccessibilityDelegate` by `value`'s impl of `UiScrollViewAccessibilityDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiScrollViewAccessibilityDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiScrollViewAccessibilityDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIScrollViewAccessibilityDelegate`, which a type conforms to through an adapter: `AnyUiScrollViewAccessibilityDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIScrollViewAccessibilityDelegate")
)]
pub trait UiScrollViewAccessibilityDelegate: Sized + 'static {
    optional_requirement!("accessibilityAttributedScrollStatus(for:)" fn accessibility_attributed_scroll_status(&self, main: MainThread, scroll_view: UiScrollView) -> Option<NsAttributedString>);
    optional_requirement!("accessibilityScrollStatus(for:)" fn accessibility_scroll_status(&self, main: MainThread, scroll_view: UiScrollView) -> Option<String>);
    optional_requirement!("scrollViewDidChangeAdjustedContentInset(_:)" fn scroll_view_did_change_adjusted_content_inset(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidEndDecelerating(_:)" fn scroll_view_did_end_decelerating(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidEndDragging(_:willDecelerate:)" fn scroll_view_did_end_dragging(&self, main: MainThread, scroll_view: UiScrollView, decelerate: bool));
    optional_requirement!("scrollViewDidEndScrollingAnimation(_:)" fn scroll_view_did_end_scrolling_animation(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidScroll(_:)" fn scroll_view_did_scroll(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidScrollToTop(_:)" fn scroll_view_did_scroll_to_top(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewDidZoom(_:)" fn scroll_view_did_zoom(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewShouldScrollToTop(_:)" fn scroll_view_should_scroll_to_top(&self, main: MainThread, scroll_view: UiScrollView) -> bool);
    optional_requirement!("scrollViewWillBeginDecelerating(_:)" fn scroll_view_will_begin_decelerating(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewWillBeginDragging(_:)" fn scroll_view_will_begin_dragging(&self, main: MainThread, scroll_view: UiScrollView));
    optional_requirement!("scrollViewWillBeginZooming(_:with:)" fn scroll_view_will_begin_zooming(&self, main: MainThread, scroll_view: UiScrollView, view: Option<UiView>));
    optional_requirement!("viewForZooming(in:)" fn view_for_zooming(&self, main: MainThread, scroll_view: UiScrollView) -> Option<UiView>);
}

/// `UIKit.UIScrollView.ContentInsetAdjustmentBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIScrollView.ContentInsetAdjustmentBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiScrollViewContentInsetAdjustmentBehavior(pub isize);
