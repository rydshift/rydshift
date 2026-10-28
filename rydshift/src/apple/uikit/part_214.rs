// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPageControl {
    /// `UIKit.UIPageControl.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiPageControl {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UIPageControl.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPageControl {
        main.never()
    }
}

/// `UIKit.UIPageControl.BackgroundStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPageControl.BackgroundStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPageControlBackgroundStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "prominent"))]
    Prominent,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "minimal"))]
    Minimal,
}

/// `UIKit.UIPageControl.Direction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPageControl.Direction")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPageControlDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "natural"))]
    Natural,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftToRight"))]
    LeftToRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightToLeft"))]
    RightToLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topToBottom"))]
    TopToBottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomToTop"))]
    BottomToTop,
}

/// `UIKit.UIPageControl.InteractionState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPageControl.InteractionState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPageControlInteractionState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "discrete"))]
    Discrete,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "continuous"))]
    Continuous,
}

/// `UIKit.UIPageControlProgress`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIPageControlProgress"))]
pub struct UiPageControlProgress {
    pub(crate) absent: Absent,
}

impl Clone for UiPageControlProgress {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPageControlProgress {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPageControlProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPageControlProgress> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPageControlProgress) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPageControlProgress {
    /// `UIKit.UIPageControlProgress.currentProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentProgress"))]
    pub fn current_progress(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControlProgress.currentProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentProgress", set))]
    pub fn set_current_progress(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControlProgress.isProgressVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isProgressVisible"))]
    pub fn is_progress_visible(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPageControlProgress.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiPageControlProgress {
        platform.never()
    }
}

/// `UIKit.UIPageControlTimerProgress`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPageControlTimerProgress")
)]
pub struct UiPageControlTimerProgress {
    pub(crate) absent: Absent,
}

impl Clone for UiPageControlTimerProgress {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPageControlTimerProgress {
    /// The value as a `UIKit.UIPageControlProgress`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_page_control_progress(&self) -> UiPageControlProgress {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPageControlTimerProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPageControlTimerProgress> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPageControlTimerProgress) -> bool {
        let _ = other;
        match self.absent {}
    }
}
