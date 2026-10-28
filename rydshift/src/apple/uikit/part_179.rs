// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiInterfaceOrientationMask {
    /// `UIKit.UIInterfaceOrientationMask.portrait`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "portrait"))]
    pub fn portrait(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }

    /// `UIKit.UIInterfaceOrientationMask.landscapeLeft`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "landscapeLeft"))]
    pub fn landscape_left(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }

    /// `UIKit.UIInterfaceOrientationMask.landscapeRight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "landscapeRight"))]
    pub fn landscape_right(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }

    /// `UIKit.UIInterfaceOrientationMask.portraitUpsideDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "portraitUpsideDown"))]
    pub fn portrait_upside_down(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }

    /// `UIKit.UIInterfaceOrientationMask.landscape`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "landscape"))]
    pub fn landscape(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }

    /// `UIKit.UIInterfaceOrientationMask.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }

    /// `UIKit.UIInterfaceOrientationMask.allButUpsideDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allButUpsideDown"))]
    pub fn all_but_upside_down(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }
}

/// `UIKit.UIInterpolatingMotionEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIInterpolatingMotionEffect", main_actor)
)]
pub struct UiInterpolatingMotionEffect {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiInterpolatingMotionEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiInterpolatingMotionEffect {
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

    /// The value, where `object` is a `UIKit.UIInterpolatingMotionEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiInterpolatingMotionEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiInterpolatingMotionEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiInterpolatingMotionEffect {
    /// `UIKit.UIInterpolatingMotionEffect.init(keyPath:type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(keyPath:type:)"))]
    pub fn with_key_path_type(
        main: MainThread,
        key_path: &str,
        type_: UiInterpolatingMotionEffectEffectType,
    ) -> UiInterpolatingMotionEffect {
        let _ = (key_path, type_);
        main.never()
    }

    /// `UIKit.UIInterpolatingMotionEffect.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiInterpolatingMotionEffect> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIInterpolatingMotionEffect.keyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyPath"))]
    pub fn key_path(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIInterpolatingMotionEffect.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> UiInterpolatingMotionEffectEffectType {
        match self.absent {}
    }

    /// `UIKit.UIInterpolatingMotionEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiInterpolatingMotionEffect {
        main.never()
    }
}

/// `UIKit.UIInterpolatingMotionEffect.EffectType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIInterpolatingMotionEffect.EffectType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiInterpolatingMotionEffectEffectType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tiltAlongHorizontalAxis"))]
    TiltAlongHorizontalAxis,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tiltAlongVerticalAxis"))]
    TiltAlongVerticalAxis,
}

/// `UIKit.UIKey`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIKey", main_actor))]
pub struct UiKey {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiKey {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiKey> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiKey) -> bool {
        let _ = other;
        match self.absent {}
    }
}
