// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIInputView.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIInputView.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiInputViewStyle(pub isize);

impl UiInputViewStyle {
    /// `UIKit.UIInputView.Style.default`.
    pub const DEFAULT: UiInputViewStyle = UiInputViewStyle(0);

    /// `UIKit.UIInputView.Style.keyboard`.
    pub const KEYBOARD: UiInputViewStyle = UiInputViewStyle(1);
}

/// `any UIKit.UIInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIInteraction", main_actor)
)]
pub struct AnyUiInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiInteraction {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIInterfaceOrientation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIInterfaceOrientation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiInterfaceOrientation(pub isize);

impl UiInterfaceOrientation {
    /// `UIKit.UIInterfaceOrientation.unknown`.
    pub const UNKNOWN: UiInterfaceOrientation = UiInterfaceOrientation(0);

    /// `UIKit.UIInterfaceOrientation.portrait`.
    pub const PORTRAIT: UiInterfaceOrientation = UiInterfaceOrientation(1);

    /// `UIKit.UIInterfaceOrientation.portraitUpsideDown`.
    pub const PORTRAIT_UPSIDE_DOWN: UiInterfaceOrientation = UiInterfaceOrientation(2);

    /// `UIKit.UIInterfaceOrientation.landscapeLeft`.
    pub const LANDSCAPE_LEFT: UiInterfaceOrientation = UiInterfaceOrientation(4);

    /// `UIKit.UIInterfaceOrientation.landscapeRight`.
    pub const LANDSCAPE_RIGHT: UiInterfaceOrientation = UiInterfaceOrientation(3);
}

/// `UIKit.UIInterfaceOrientationMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIInterfaceOrientationMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiInterfaceOrientationMask(pub usize);

impl std::ops::BitOr for UiInterfaceOrientationMask {
    type Output = UiInterfaceOrientationMask;

    fn bitor(self, other: UiInterfaceOrientationMask) -> UiInterfaceOrientationMask {
        UiInterfaceOrientationMask(self.0 | other.0)
    }
}

impl UiInterfaceOrientationMask {
    /// `UIKit.UIInterfaceOrientationMask.portrait`.
    pub const PORTRAIT: UiInterfaceOrientationMask = UiInterfaceOrientationMask(2);

    /// `UIKit.UIInterfaceOrientationMask.landscapeLeft`.
    pub const LANDSCAPE_LEFT: UiInterfaceOrientationMask = UiInterfaceOrientationMask(16);

    /// `UIKit.UIInterfaceOrientationMask.landscapeRight`.
    pub const LANDSCAPE_RIGHT: UiInterfaceOrientationMask = UiInterfaceOrientationMask(8);

    /// `UIKit.UIInterfaceOrientationMask.portraitUpsideDown`.
    pub const PORTRAIT_UPSIDE_DOWN: UiInterfaceOrientationMask = UiInterfaceOrientationMask(4);

    /// `UIKit.UIInterfaceOrientationMask.landscape`.
    pub const LANDSCAPE: UiInterfaceOrientationMask = UiInterfaceOrientationMask(24);

    /// `UIKit.UIInterfaceOrientationMask.all`.
    pub const ALL: UiInterfaceOrientationMask = UiInterfaceOrientationMask(30);

    /// `UIKit.UIInterfaceOrientationMask.allButUpsideDown`.
    pub const ALL_BUT_UPSIDE_DOWN: UiInterfaceOrientationMask = UiInterfaceOrientationMask(26);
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
    rydshift_tool::apple(raw = "UIKit.UIInterpolatingMotionEffect.EffectType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiInterpolatingMotionEffectEffectType(pub isize);

impl UiInterpolatingMotionEffectEffectType {
    /// `UIKit.UIInterpolatingMotionEffect.EffectType.tiltAlongHorizontalAxis`.
    pub const TILT_ALONG_HORIZONTAL_AXIS: UiInterpolatingMotionEffectEffectType =
        UiInterpolatingMotionEffectEffectType(0);

    /// `UIKit.UIInterpolatingMotionEffect.EffectType.tiltAlongVerticalAxis`.
    pub const TILT_ALONG_VERTICAL_AXIS: UiInterpolatingMotionEffectEffectType =
        UiInterpolatingMotionEffectEffectType(1);
}
