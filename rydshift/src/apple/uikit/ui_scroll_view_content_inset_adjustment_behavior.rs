// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `any UIKit.UIScrollViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIScrollViewDelegate", main_actor)
)]
pub struct AnyUiScrollViewDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiScrollViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiScrollViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiScrollViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiScrollViewDelegate {
    /// An object that conforms to `UIKit.UIScrollViewDelegate` by `value`'s impl of `UiScrollViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiScrollViewDelegate>(main: MainThread, value: T) -> AnyUiScrollViewDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIScrollViewDelegate`, which a type conforms to through an adapter: `AnyUiScrollViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UIScrollViewDelegate"))]
pub trait UiScrollViewDelegate: Sized + 'static {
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

/// `UIKit.UIScrollView.IndexDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIScrollView.IndexDisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiScrollViewIndexDisplayMode(pub isize);

impl UiScrollViewIndexDisplayMode {
    /// `UIKit.UIScrollView.IndexDisplayMode.automatic`.
    pub const AUTOMATIC: UiScrollViewIndexDisplayMode = UiScrollViewIndexDisplayMode(0);

    /// `UIKit.UIScrollView.IndexDisplayMode.alwaysHidden`.
    pub const ALWAYS_HIDDEN: UiScrollViewIndexDisplayMode = UiScrollViewIndexDisplayMode(1);
}

/// `UIKit.UIScrollView.IndicatorStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIScrollView.IndicatorStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiScrollViewIndicatorStyle(pub isize);

impl UiScrollViewIndicatorStyle {
    /// `UIKit.UIScrollView.IndicatorStyle.default`.
    pub const DEFAULT: UiScrollViewIndicatorStyle = UiScrollViewIndicatorStyle(0);

    /// `UIKit.UIScrollView.IndicatorStyle.black`.
    pub const BLACK: UiScrollViewIndicatorStyle = UiScrollViewIndicatorStyle(1);

    /// `UIKit.UIScrollView.IndicatorStyle.white`.
    pub const WHITE: UiScrollViewIndicatorStyle = UiScrollViewIndicatorStyle(2);
}

/// `UIKit.UIScrollView.KeyboardDismissMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIScrollView.KeyboardDismissMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiScrollViewKeyboardDismissMode(pub isize);

impl UiScrollViewKeyboardDismissMode {
    /// `UIKit.UIScrollView.KeyboardDismissMode.none`.
    pub const NONE: UiScrollViewKeyboardDismissMode = UiScrollViewKeyboardDismissMode(0);

    /// `UIKit.UIScrollView.KeyboardDismissMode.onDrag`.
    pub const ON_DRAG: UiScrollViewKeyboardDismissMode = UiScrollViewKeyboardDismissMode(1);

    /// `UIKit.UIScrollView.KeyboardDismissMode.interactive`.
    pub const INTERACTIVE: UiScrollViewKeyboardDismissMode = UiScrollViewKeyboardDismissMode(2);

    /// `UIKit.UIScrollView.KeyboardDismissMode.onDragWithAccessory`.
    pub const ON_DRAG_WITH_ACCESSORY: UiScrollViewKeyboardDismissMode =
        UiScrollViewKeyboardDismissMode(3);

    /// `UIKit.UIScrollView.KeyboardDismissMode.interactiveWithAccessory`.
    pub const INTERACTIVE_WITH_ACCESSORY: UiScrollViewKeyboardDismissMode =
        UiScrollViewKeyboardDismissMode(4);
}
