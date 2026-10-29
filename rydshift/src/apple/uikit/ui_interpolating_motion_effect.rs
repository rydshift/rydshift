// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `any UIKit.UIItemProviderPresentationSizeProviding`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIItemProviderPresentationSizeProviding", main_actor)
)]
pub struct AnyUiItemProviderPresentationSizeProviding {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiItemProviderPresentationSizeProviding {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiItemProviderPresentationSizeProviding {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiItemProviderPresentationSizeProviding) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIItemProviderReadingAugmentationDesignating`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIItemProviderReadingAugmentationDesignating")
)]
pub struct AnyUiItemProviderReadingAugmentationDesignating {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiItemProviderReadingAugmentationDesignating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiItemProviderReadingAugmentationDesignating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiItemProviderReadingAugmentationDesignating) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIItemProviderReadingAugmentationProviding`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIItemProviderReadingAugmentationProviding")
)]
pub struct AnyUiItemProviderReadingAugmentationProviding {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiItemProviderReadingAugmentationProviding {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiItemProviderReadingAugmentationProviding {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiItemProviderReadingAugmentationProviding) -> bool {
        let _ = other;
        match self.absent {}
    }
}
