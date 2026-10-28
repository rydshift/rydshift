// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UISearchBar`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISearchBar", main_actor)
)]
pub struct UiSearchBar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSearchBar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSearchBar {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISearchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSearchBar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSearchBar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSearchBar {
    /// `UIKit.UISearchBar.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSearchBar {
        main.never()
    }

    /// `UIKit.UISearchBar.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiSearchBar {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UISearchBar.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSearchBar> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISearchBar.barStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barStyle"))]
    pub fn bar_style(&self) -> UiBarStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.barStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barStyle", set))]
    pub fn set_bar_style(&self, value: UiBarStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text", set))]
    pub fn set_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.prompt`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prompt"))]
    pub fn prompt(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.prompt`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prompt", set))]
    pub fn set_prompt(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.placeholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholder"))]
    pub fn placeholder(&self) -> Option<String> {
        match self.absent {}
    }
}
