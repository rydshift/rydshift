// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiVibrancyEffectStyle {
    /// `UIKit.UIVibrancyEffectStyle.label`.
    pub const LABEL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(0);

    /// `UIKit.UIVibrancyEffectStyle.secondaryLabel`.
    pub const SECONDARY_LABEL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(1);

    /// `UIKit.UIVibrancyEffectStyle.tertiaryLabel`.
    pub const TERTIARY_LABEL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(2);

    /// `UIKit.UIVibrancyEffectStyle.quaternaryLabel`.
    pub const QUATERNARY_LABEL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(3);

    /// `UIKit.UIVibrancyEffectStyle.fill`.
    pub const FILL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(4);

    /// `UIKit.UIVibrancyEffectStyle.secondaryFill`.
    pub const SECONDARY_FILL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(5);

    /// `UIKit.UIVibrancyEffectStyle.tertiaryFill`.
    pub const TERTIARY_FILL: UiVibrancyEffectStyle = UiVibrancyEffectStyle(6);

    /// `UIKit.UIVibrancyEffectStyle.separator`.
    pub const SEPARATOR: UiVibrancyEffectStyle = UiVibrancyEffectStyle(7);
}

/// `UIKit.UIVideoEditorController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIVideoEditorController", main_actor)
)]
pub struct UiVideoEditorController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiVideoEditorController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiVideoEditorController {
    /// The value as a `UIKit.UINavigationController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_navigation_controller(&self) -> UiNavigationController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIVideoEditorController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiVideoEditorController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiVideoEditorController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
