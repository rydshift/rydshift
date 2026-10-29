// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiModalPresentationStyle {
    /// `UIKit.UIModalPresentationStyle.fullScreen`.
    pub const FULL_SCREEN: UiModalPresentationStyle = UiModalPresentationStyle(0);

    /// `UIKit.UIModalPresentationStyle.pageSheet`.
    pub const PAGE_SHEET: UiModalPresentationStyle = UiModalPresentationStyle(1);

    /// `UIKit.UIModalPresentationStyle.formSheet`.
    pub const FORM_SHEET: UiModalPresentationStyle = UiModalPresentationStyle(2);

    /// `UIKit.UIModalPresentationStyle.currentContext`.
    pub const CURRENT_CONTEXT: UiModalPresentationStyle = UiModalPresentationStyle(3);

    /// `UIKit.UIModalPresentationStyle.custom`.
    pub const CUSTOM: UiModalPresentationStyle = UiModalPresentationStyle(4);

    /// `UIKit.UIModalPresentationStyle.overFullScreen`.
    pub const OVER_FULL_SCREEN: UiModalPresentationStyle = UiModalPresentationStyle(5);

    /// `UIKit.UIModalPresentationStyle.overCurrentContext`.
    pub const OVER_CURRENT_CONTEXT: UiModalPresentationStyle = UiModalPresentationStyle(6);

    /// `UIKit.UIModalPresentationStyle.popover`.
    pub const POPOVER: UiModalPresentationStyle = UiModalPresentationStyle(7);

    /// `UIKit.UIModalPresentationStyle.none`.
    pub const NONE: UiModalPresentationStyle = UiModalPresentationStyle(-1);

    /// `UIKit.UIModalPresentationStyle.automatic`.
    pub const AUTOMATIC: UiModalPresentationStyle = UiModalPresentationStyle(-2);
}

/// `UIKit.UIModalTransitionStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIModalTransitionStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiModalTransitionStyle(pub isize);

impl UiModalTransitionStyle {
    /// `UIKit.UIModalTransitionStyle.coverVertical`.
    pub const COVER_VERTICAL: UiModalTransitionStyle = UiModalTransitionStyle(0);

    /// `UIKit.UIModalTransitionStyle.flipHorizontal`.
    pub const FLIP_HORIZONTAL: UiModalTransitionStyle = UiModalTransitionStyle(1);

    /// `UIKit.UIModalTransitionStyle.crossDissolve`.
    pub const CROSS_DISSOLVE: UiModalTransitionStyle = UiModalTransitionStyle(2);

    /// `UIKit.UIModalTransitionStyle.partialCurl`.
    pub const PARTIAL_CURL: UiModalTransitionStyle = UiModalTransitionStyle(3);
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

impl UiMotionEffectGroup {
    /// `UIKit.UIMotionEffectGroup.motionEffects`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "motionEffects"))]
    pub fn motion_effects(&self) -> Option<Vec<UiMotionEffect>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIMotionEffectGroup.motionEffects`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "motionEffects", set))]
    pub fn set_motion_effects(&self, value: Option<&[&UiMotionEffect]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIMotionEffectGroup.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiMotionEffectGroup {
        main.never()
    }

    /// `UIKit.UIMotionEffectGroup.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiMotionEffectGroup> {
        let _ = coder;
        main.never()
    }
}
