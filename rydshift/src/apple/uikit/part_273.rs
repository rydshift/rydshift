// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.UIScrollView.visibleSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleSize"))]
    pub fn visible_size(&self) -> CgSize {
        match self.absent {}
    }
}

/// `UIKit.UIScrollView.ContentInsetAdjustmentBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIScrollView.ContentInsetAdjustmentBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiScrollViewContentInsetAdjustmentBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scrollableAxes"))]
    ScrollableAxes,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "never"))]
    Never,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "always"))]
    Always,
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

/// `UIKit.UIScrollView.IndexDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIScrollView.IndexDisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiScrollViewIndexDisplayMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alwaysHidden"))]
    AlwaysHidden,
}

/// `UIKit.UIScrollView.IndicatorStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIScrollView.IndicatorStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiScrollViewIndicatorStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "black"))]
    Black,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "white"))]
    White,
}

/// `UIKit.UIScrollView.KeyboardDismissMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIScrollView.KeyboardDismissMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiScrollViewKeyboardDismissMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "onDrag"))]
    OnDrag,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "interactive"))]
    Interactive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "onDragWithAccessory"))]
    OnDragWithAccessory,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "interactiveWithAccessory"))]
    InteractiveWithAccessory,
}
