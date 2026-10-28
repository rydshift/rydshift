// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSViewAnimation`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSViewAnimation"))]
pub struct NsViewAnimation {
    pub(crate) absent: Absent,
}

impl Clone for NsViewAnimation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewAnimation {
    /// The value as a `AppKit.NSAnimation`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_animation(&self) -> NsAnimation {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSViewAnimation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsViewAnimation> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsViewAnimation) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsViewAnimation {
    /// `AppKit.NSViewAnimation.init(duration:animationCurve:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(duration:animationCurve:)")
    )]
    pub fn with_duration_animation_curve(
        platform: Platform,
        duration: f64,
        animation_curve: NsAnimationCurve,
    ) -> NsViewAnimation {
        let _ = (duration, animation_curve);
        platform.never()
    }

    /// `AppKit.NSViewAnimation.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsViewAnimation> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSViewAnimation.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsViewAnimation {
        platform.never()
    }
}

/// `AppKit.NSViewAnimation.EffectName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSViewAnimation.EffectName")
)]
pub struct NsViewAnimationEffectName {
    pub(crate) absent: Absent,
}

impl Clone for NsViewAnimationEffectName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewAnimationEffectName {
    /// `AppKit.NSViewAnimation.EffectName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsViewAnimationEffectName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSViewAnimation.EffectName.fadeIn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fadeIn"))]
    pub fn fade_in(platform: Platform) -> NsViewAnimationEffectName {
        platform.never()
    }

    /// `AppKit.NSViewAnimation.EffectName.fadeOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fadeOut"))]
    pub fn fade_out(platform: Platform) -> NsViewAnimationEffectName {
        platform.never()
    }
}

/// `AppKit.NSViewAnimation.Key`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSViewAnimation.Key")
)]
pub struct NsViewAnimationKey {
    pub(crate) absent: Absent,
}

impl Clone for NsViewAnimationKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewAnimationKey {
    /// `AppKit.NSViewAnimation.Key.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsViewAnimationKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSViewAnimation.Key.target`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "target"))]
    pub fn target(platform: Platform) -> NsViewAnimationKey {
        platform.never()
    }

    /// `AppKit.NSViewAnimation.Key.startFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "startFrame"))]
    pub fn start_frame(platform: Platform) -> NsViewAnimationKey {
        platform.never()
    }

    /// `AppKit.NSViewAnimation.Key.endFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "endFrame"))]
    pub fn end_frame(platform: Platform) -> NsViewAnimationKey {
        platform.never()
    }

    /// `AppKit.NSViewAnimation.Key.effect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "effect"))]
    pub fn effect(platform: Platform) -> NsViewAnimationKey {
        platform.never()
    }
}

/// `AppKit.NSView.AutoresizingMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSView.AutoresizingMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsViewAutoresizingMask(pub usize);

impl std::ops::BitOr for NsViewAutoresizingMask {
    type Output = NsViewAutoresizingMask;

    fn bitor(self, other: NsViewAutoresizingMask) -> NsViewAutoresizingMask {
        NsViewAutoresizingMask(self.0 | other.0)
    }
}

impl NsViewAutoresizingMask {
    /// `AppKit.NSView.AutoresizingMask.none`.
    pub const NONE: NsViewAutoresizingMask = NsViewAutoresizingMask(0);

    /// `AppKit.NSView.AutoresizingMask.minXMargin`.
    pub const MIN_X_MARGIN: NsViewAutoresizingMask = NsViewAutoresizingMask(1);

    /// `AppKit.NSView.AutoresizingMask.width`.
    pub const WIDTH: NsViewAutoresizingMask = NsViewAutoresizingMask(2);

    /// `AppKit.NSView.AutoresizingMask.maxXMargin`.
    pub const MAX_X_MARGIN: NsViewAutoresizingMask = NsViewAutoresizingMask(4);

    /// `AppKit.NSView.AutoresizingMask.minYMargin`.
    pub const MIN_Y_MARGIN: NsViewAutoresizingMask = NsViewAutoresizingMask(8);

    /// `AppKit.NSView.AutoresizingMask.height`.
    pub const HEIGHT: NsViewAutoresizingMask = NsViewAutoresizingMask(16);

    /// `AppKit.NSView.AutoresizingMask.maxYMargin`.
    pub const MAX_Y_MARGIN: NsViewAutoresizingMask = NsViewAutoresizingMask(32);
}

/// `AppKit.NSView.BackgroundStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSView.BackgroundStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsViewBackgroundStyle(pub isize);

impl NsViewBackgroundStyle {
    /// `AppKit.NSView.BackgroundStyle.normal`.
    pub const NORMAL: NsViewBackgroundStyle = NsViewBackgroundStyle(0);

    /// `AppKit.NSView.BackgroundStyle.emphasized`.
    pub const EMPHASIZED: NsViewBackgroundStyle = NsViewBackgroundStyle(1);

    /// `AppKit.NSView.BackgroundStyle.raised`.
    pub const RAISED: NsViewBackgroundStyle = NsViewBackgroundStyle(2);

    /// `AppKit.NSView.BackgroundStyle.lowered`.
    pub const LOWERED: NsViewBackgroundStyle = NsViewBackgroundStyle(3);
}
