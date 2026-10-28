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
    rydshift_tool::apple(structure = "AppKit.NSView.AutoresizingMask")
)]
pub struct NsViewAutoresizingMask {
    pub(crate) absent: Absent,
}

impl Clone for NsViewAutoresizingMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewAutoresizingMask {
    /// `AppKit.NSView.AutoresizingMask.none`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "none", main_actor))]
    pub fn none(main: MainThread) -> NsViewAutoresizingMask {
        main.never()
    }

    /// `AppKit.NSView.AutoresizingMask.minXMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "minXMargin", main_actor)
    )]
    pub fn min_x_margin(main: MainThread) -> NsViewAutoresizingMask {
        main.never()
    }

    /// `AppKit.NSView.AutoresizingMask.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "width", main_actor))]
    pub fn width(main: MainThread) -> NsViewAutoresizingMask {
        main.never()
    }

    /// `AppKit.NSView.AutoresizingMask.maxXMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "maxXMargin", main_actor)
    )]
    pub fn max_x_margin(main: MainThread) -> NsViewAutoresizingMask {
        main.never()
    }

    /// `AppKit.NSView.AutoresizingMask.minYMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "minYMargin", main_actor)
    )]
    pub fn min_y_margin(main: MainThread) -> NsViewAutoresizingMask {
        main.never()
    }

    /// `AppKit.NSView.AutoresizingMask.height`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "height", main_actor))]
    pub fn height(main: MainThread) -> NsViewAutoresizingMask {
        main.never()
    }

    /// `AppKit.NSView.AutoresizingMask.maxYMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "maxYMargin", main_actor)
    )]
    pub fn max_y_margin(main: MainThread) -> NsViewAutoresizingMask {
        main.never()
    }
}
