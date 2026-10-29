// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIScrollViewAccessibilityDelegate`, which a type conforms to through an adapter: `AnyUiScrollViewAccessibilityDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIScrollViewAccessibilityDelegate")
)]
pub trait UiScrollViewAccessibilityDelegate: Sized + 'static {
    /// `UIKit.UIScrollViewAccessibilityDelegate.accessibilityAttributedScrollStatus(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityAttributedScrollStatus(for:)")
    )]
    fn accessibility_attributed_scroll_status(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
    ) -> Option<NsAttributedString> {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.accessibilityScrollStatus(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityScrollStatus(for:)")
    )]
    fn accessibility_scroll_status(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
    ) -> Option<String> {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.scrollViewDidChangeAdjustedContentInset(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidChangeAdjustedContentInset(_:)")
    )]
    fn scroll_view_did_change_adjusted_content_inset(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
    ) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.scrollViewDidEndDecelerating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidEndDecelerating(_:)")
    )]
    fn scroll_view_did_end_decelerating(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.scrollViewDidEndDragging(_:willDecelerate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidEndDragging(_:willDecelerate:)")
    )]
    fn scroll_view_did_end_dragging(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
        decelerate: bool,
    ) {
        let _ = (scroll_view, decelerate);
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.scrollViewDidEndScrollingAnimation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidEndScrollingAnimation(_:)")
    )]
    fn scroll_view_did_end_scrolling_animation(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.scrollViewDidScroll(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidScroll(_:)")
    )]
    fn scroll_view_did_scroll(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.scrollViewDidScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewDidScrollToTop(_:)")
    )]
    fn scroll_view_did_scroll_to_top(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.scrollViewDidZoom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "scrollViewDidZoom(_:)"))]
    fn scroll_view_did_zoom(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.scrollViewShouldScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewShouldScrollToTop(_:)")
    )]
    fn scroll_view_should_scroll_to_top(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
    ) -> bool {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.scrollViewWillBeginDecelerating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewWillBeginDecelerating(_:)")
    )]
    fn scroll_view_will_begin_decelerating(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.scrollViewWillBeginDragging(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewWillBeginDragging(_:)")
    )]
    fn scroll_view_will_begin_dragging(&self, main: MainThread, scroll_view: UiScrollView) {
        let _ = scroll_view;
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.scrollViewWillBeginZooming(_:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrollViewWillBeginZooming(_:with:)")
    )]
    fn scroll_view_will_begin_zooming(
        &self,
        main: MainThread,
        scroll_view: UiScrollView,
        view: Option<UiView>,
    ) {
        let _ = (scroll_view, view);
        main.never()
    }

    /// `UIKit.UIScrollViewAccessibilityDelegate.viewForZooming(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "viewForZooming(in:)"))]
    fn view_for_zooming(&self, main: MainThread, scroll_view: UiScrollView) -> Option<UiView> {
        let _ = scroll_view;
        main.never()
    }
}

/// `UIKit.UIScrollView.ContentInsetAdjustmentBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIScrollView.ContentInsetAdjustmentBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiScrollViewContentInsetAdjustmentBehavior(pub isize);

impl UiScrollViewContentInsetAdjustmentBehavior {
    /// `UIKit.UIScrollView.ContentInsetAdjustmentBehavior.automatic`.
    pub const AUTOMATIC: UiScrollViewContentInsetAdjustmentBehavior =
        UiScrollViewContentInsetAdjustmentBehavior(0);

    /// `UIKit.UIScrollView.ContentInsetAdjustmentBehavior.scrollableAxes`.
    pub const SCROLLABLE_AXES: UiScrollViewContentInsetAdjustmentBehavior =
        UiScrollViewContentInsetAdjustmentBehavior(1);

    /// `UIKit.UIScrollView.ContentInsetAdjustmentBehavior.never`.
    pub const NEVER: UiScrollViewContentInsetAdjustmentBehavior =
        UiScrollViewContentInsetAdjustmentBehavior(2);

    /// `UIKit.UIScrollView.ContentInsetAdjustmentBehavior.always`.
    pub const ALWAYS: UiScrollViewContentInsetAdjustmentBehavior =
        UiScrollViewContentInsetAdjustmentBehavior(3);
}

/// `UIKit.UIScrollView.DecelerationRate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIScrollView.DecelerationRate")
)]
pub struct UiScrollViewDecelerationRate {
    pub(crate) absent: Absent,
}

impl Clone for UiScrollViewDecelerationRate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiScrollViewDecelerationRate {
    /// `UIKit.UIScrollView.DecelerationRate.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: f64) -> UiScrollViewDecelerationRate {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIScrollView.DecelerationRate.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "normal", main_actor))]
    pub fn normal(main: MainThread) -> UiScrollViewDecelerationRate {
        main.never()
    }

    /// `UIKit.UIScrollView.DecelerationRate.fast`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fast", main_actor))]
    pub fn fast(main: MainThread) -> UiScrollViewDecelerationRate {
        main.never()
    }
}
