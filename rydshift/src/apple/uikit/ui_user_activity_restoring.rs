// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIUserActivityRestoring`, which a type conforms to through an adapter: `AnyUiUserActivityRestoring::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIUserActivityRestoring")
)]
pub trait UiUserActivityRestoring: Sized + 'static {
    /// `UIKit.UIUserActivityRestoring.restoreUserActivityState(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "restoreUserActivityState(_:)")
    )]
    fn restore_user_activity_state(&self, main: MainThread, user_activity: NsUserActivity);
}

/// `UIKit.UIUserInterfaceActiveAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIUserInterfaceActiveAppearance")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiUserInterfaceActiveAppearance(pub isize);

impl UiUserInterfaceActiveAppearance {
    /// `UIKit.UIUserInterfaceActiveAppearance.unspecified`.
    pub const UNSPECIFIED: UiUserInterfaceActiveAppearance = UiUserInterfaceActiveAppearance(-1);

    /// `UIKit.UIUserInterfaceActiveAppearance.inactive`.
    pub const INACTIVE: UiUserInterfaceActiveAppearance = UiUserInterfaceActiveAppearance(0);

    /// `UIKit.UIUserInterfaceActiveAppearance.active`.
    pub const ACTIVE: UiUserInterfaceActiveAppearance = UiUserInterfaceActiveAppearance(1);
}

/// `UIKit.UIUserInterfaceIdiom`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIUserInterfaceIdiom"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiUserInterfaceIdiom(pub isize);

impl UiUserInterfaceIdiom {
    /// `UIKit.UIUserInterfaceIdiom.unspecified`.
    pub const UNSPECIFIED: UiUserInterfaceIdiom = UiUserInterfaceIdiom(-1);

    /// `UIKit.UIUserInterfaceIdiom.phone`.
    pub const PHONE: UiUserInterfaceIdiom = UiUserInterfaceIdiom(0);

    /// `UIKit.UIUserInterfaceIdiom.pad`.
    pub const PAD: UiUserInterfaceIdiom = UiUserInterfaceIdiom(1);

    /// `UIKit.UIUserInterfaceIdiom.tv`.
    pub const TV: UiUserInterfaceIdiom = UiUserInterfaceIdiom(2);

    /// `UIKit.UIUserInterfaceIdiom.carPlay`.
    pub const CAR_PLAY: UiUserInterfaceIdiom = UiUserInterfaceIdiom(3);

    /// `UIKit.UIUserInterfaceIdiom.mac`.
    pub const MAC: UiUserInterfaceIdiom = UiUserInterfaceIdiom(5);

    /// `UIKit.UIUserInterfaceIdiom.vision`.
    pub const VISION: UiUserInterfaceIdiom = UiUserInterfaceIdiom(6);
}

/// `UIKit.UIUserInterfaceLayoutDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIUserInterfaceLayoutDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiUserInterfaceLayoutDirection(pub isize);

impl UiUserInterfaceLayoutDirection {
    /// `UIKit.UIUserInterfaceLayoutDirection.leftToRight`.
    pub const LEFT_TO_RIGHT: UiUserInterfaceLayoutDirection = UiUserInterfaceLayoutDirection(0);

    /// `UIKit.UIUserInterfaceLayoutDirection.rightToLeft`.
    pub const RIGHT_TO_LEFT: UiUserInterfaceLayoutDirection = UiUserInterfaceLayoutDirection(1);
}

/// `UIKit.UIUserInterfaceLevel`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIUserInterfaceLevel"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiUserInterfaceLevel(pub isize);

impl UiUserInterfaceLevel {
    /// `UIKit.UIUserInterfaceLevel.unspecified`.
    pub const UNSPECIFIED: UiUserInterfaceLevel = UiUserInterfaceLevel(-1);

    /// `UIKit.UIUserInterfaceLevel.base`.
    pub const BASE: UiUserInterfaceLevel = UiUserInterfaceLevel(0);

    /// `UIKit.UIUserInterfaceLevel.elevated`.
    pub const ELEVATED: UiUserInterfaceLevel = UiUserInterfaceLevel(1);
}

/// `UIKit.UIUserInterfaceSizeClass`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIUserInterfaceSizeClass"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiUserInterfaceSizeClass(pub isize);

impl UiUserInterfaceSizeClass {
    /// `UIKit.UIUserInterfaceSizeClass.unspecified`.
    pub const UNSPECIFIED: UiUserInterfaceSizeClass = UiUserInterfaceSizeClass(0);

    /// `UIKit.UIUserInterfaceSizeClass.compact`.
    pub const COMPACT: UiUserInterfaceSizeClass = UiUserInterfaceSizeClass(1);

    /// `UIKit.UIUserInterfaceSizeClass.regular`.
    pub const REGULAR: UiUserInterfaceSizeClass = UiUserInterfaceSizeClass(2);
}

/// `UIKit.UIUserInterfaceStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIUserInterfaceStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiUserInterfaceStyle(pub isize);

impl UiUserInterfaceStyle {
    /// `UIKit.UIUserInterfaceStyle.unspecified`.
    pub const UNSPECIFIED: UiUserInterfaceStyle = UiUserInterfaceStyle(0);

    /// `UIKit.UIUserInterfaceStyle.light`.
    pub const LIGHT: UiUserInterfaceStyle = UiUserInterfaceStyle(1);

    /// `UIKit.UIUserInterfaceStyle.dark`.
    pub const DARK: UiUserInterfaceStyle = UiUserInterfaceStyle(2);
}

/// `UIKit.UIVibrancyEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIVibrancyEffect", main_actor)
)]
pub struct UiVibrancyEffect {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiVibrancyEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiVibrancyEffect {
    /// The value as a `UIKit.UIVisualEffect`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_visual_effect(&self) -> UiVisualEffect {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIVibrancyEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiVibrancyEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiVibrancyEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiVibrancyEffect {
    /// `UIKit.UIVibrancyEffect.init(blurEffect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(blurEffect:)"))]
    pub fn with_blur_effect(main: MainThread, blur_effect: &UiBlurEffect) -> UiVibrancyEffect {
        let _ = blur_effect;
        main.never()
    }

    /// `UIKit.UIVibrancyEffect.init(blurEffect:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(blurEffect:style:)"))]
    pub fn with_blur_effect_style(
        main: MainThread,
        blur_effect: &UiBlurEffect,
        style: UiVibrancyEffectStyle,
    ) -> UiVibrancyEffect {
        let _ = (blur_effect, style);
        main.never()
    }

    /// `UIKit.UIVibrancyEffect.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiVibrancyEffect> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIVibrancyEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiVibrancyEffect {
        main.never()
    }
}

/// `UIKit.UIVibrancyEffectStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIVibrancyEffectStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiVibrancyEffectStyle(pub isize);
