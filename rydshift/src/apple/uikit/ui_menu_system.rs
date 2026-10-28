// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIMenuSystem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIMenuSystem", main_actor)
)]
pub struct UiMenuSystem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiMenuSystem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiMenuSystem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIMenuSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiMenuSystem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiMenuSystem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiMenuSystem {
    /// `UIKit.UIMenuSystem.main`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "main"))]
    pub fn main(main: MainThread) -> UiMenuSystem {
        main.never()
    }

    /// `UIKit.UIMenuSystem.context`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "context"))]
    pub fn context(main: MainThread) -> UiMenuSystem {
        main.never()
    }

    /// `UIKit.UIMenuSystem.setNeedsRebuild()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsRebuild()"))]
    pub fn set_needs_rebuild(&self) {
        match self.absent {}
    }

    /// `UIKit.UIMenuSystem.setNeedsRevalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsRevalidate()"))]
    pub fn set_needs_revalidate(&self) {
        match self.absent {}
    }
}

/// `UIKit.UIModalPresentationStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIModalPresentationStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiModalPresentationStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fullScreen"))]
    FullScreen,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pageSheet"))]
    PageSheet,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "formSheet"))]
    FormSheet,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "currentContext"))]
    CurrentContext,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "custom"))]
    Custom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "overFullScreen"))]
    OverFullScreen,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "overCurrentContext"))]
    OverCurrentContext,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "popover"))]
    Popover,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
}

/// `UIKit.UIModalTransitionStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIModalTransitionStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiModalTransitionStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "coverVertical"))]
    CoverVertical,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "flipHorizontal"))]
    FlipHorizontal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "crossDissolve"))]
    CrossDissolve,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "partialCurl"))]
    PartialCurl,
}

/// `UIKit.UIMotionEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIMotionEffect", main_actor)
)]
pub struct UiMotionEffect {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiMotionEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiMotionEffect {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIMotionEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiMotionEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiMotionEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiMotionEffect {
    /// `UIKit.UIMotionEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiMotionEffect {
        main.never()
    }

    /// `UIKit.UIMotionEffect.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiMotionEffect> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIMotionEffect.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `UIKit.UIMotionEffectGroup`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIMotionEffectGroup", main_actor)
)]
pub struct UiMotionEffectGroup {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiMotionEffectGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiMotionEffectGroup {
    /// The value as a `UIKit.UIMotionEffect`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_motion_effect(&self) -> UiMotionEffect {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIMotionEffectGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiMotionEffectGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiMotionEffectGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}
