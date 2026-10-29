// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPageControlInteractionState {
    /// `UIKit.UIPageControl.InteractionState.none`.
    pub const NONE: UiPageControlInteractionState = UiPageControlInteractionState(0);

    /// `UIKit.UIPageControl.InteractionState.discrete`.
    pub const DISCRETE: UiPageControlInteractionState = UiPageControlInteractionState(1);

    /// `UIKit.UIPageControl.InteractionState.continuous`.
    pub const CONTINUOUS: UiPageControlInteractionState = UiPageControlInteractionState(2);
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
    /// `UIKit.UIPageControlProgress.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPageControlProgressDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControlProgress.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPageControlProgressDelegate>) {
        let _ = value;
        match self.absent {}
    }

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

/// `any UIKit.UIPageControlProgressDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPageControlProgressDelegate")
)]
pub struct AnyUiPageControlProgressDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiPageControlProgressDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiPageControlProgressDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPageControlProgressDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPageControlProgressDelegate {
    /// An object that conforms to `UIKit.UIPageControlProgressDelegate` by `value`'s impl of `UiPageControlProgressDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPageControlProgressDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiPageControlProgressDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPageControlProgressDelegate`, which a type conforms to through an adapter: `AnyUiPageControlProgressDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPageControlProgressDelegate")
)]
pub trait UiPageControlProgressDelegate: Sized + 'static {}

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
