// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBlurEffect {
    /// `UIKit.UIBlurEffect.init(style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:)"))]
    pub fn with_style(main: MainThread, style: UiBlurEffectStyle) -> UiBlurEffect {
        let _ = style;
        main.never()
    }

    /// `UIKit.UIBlurEffect.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiBlurEffect> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIBlurEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiBlurEffect {
        main.never()
    }
}

/// `UIKit.UIBlurEffect.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIBlurEffect.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiBlurEffectStyle(pub isize);

impl UiBlurEffectStyle {
    /// `UIKit.UIBlurEffect.Style.extraLight`.
    pub const EXTRA_LIGHT: UiBlurEffectStyle = UiBlurEffectStyle(0);

    /// `UIKit.UIBlurEffect.Style.light`.
    pub const LIGHT: UiBlurEffectStyle = UiBlurEffectStyle(1);

    /// `UIKit.UIBlurEffect.Style.dark`.
    pub const DARK: UiBlurEffectStyle = UiBlurEffectStyle(2);

    /// `UIKit.UIBlurEffect.Style.regular`.
    pub const REGULAR: UiBlurEffectStyle = UiBlurEffectStyle(4);

    /// `UIKit.UIBlurEffect.Style.prominent`.
    pub const PROMINENT: UiBlurEffectStyle = UiBlurEffectStyle(5);

    /// `UIKit.UIBlurEffect.Style.systemUltraThinMaterial`.
    pub const SYSTEM_ULTRA_THIN_MATERIAL: UiBlurEffectStyle = UiBlurEffectStyle(6);

    /// `UIKit.UIBlurEffect.Style.systemThinMaterial`.
    pub const SYSTEM_THIN_MATERIAL: UiBlurEffectStyle = UiBlurEffectStyle(7);

    /// `UIKit.UIBlurEffect.Style.systemMaterial`.
    pub const SYSTEM_MATERIAL: UiBlurEffectStyle = UiBlurEffectStyle(8);

    /// `UIKit.UIBlurEffect.Style.systemThickMaterial`.
    pub const SYSTEM_THICK_MATERIAL: UiBlurEffectStyle = UiBlurEffectStyle(9);

    /// `UIKit.UIBlurEffect.Style.systemChromeMaterial`.
    pub const SYSTEM_CHROME_MATERIAL: UiBlurEffectStyle = UiBlurEffectStyle(10);

    /// `UIKit.UIBlurEffect.Style.systemUltraThinMaterialLight`.
    pub const SYSTEM_ULTRA_THIN_MATERIAL_LIGHT: UiBlurEffectStyle = UiBlurEffectStyle(11);

    /// `UIKit.UIBlurEffect.Style.systemThinMaterialLight`.
    pub const SYSTEM_THIN_MATERIAL_LIGHT: UiBlurEffectStyle = UiBlurEffectStyle(12);

    /// `UIKit.UIBlurEffect.Style.systemMaterialLight`.
    pub const SYSTEM_MATERIAL_LIGHT: UiBlurEffectStyle = UiBlurEffectStyle(13);

    /// `UIKit.UIBlurEffect.Style.systemThickMaterialLight`.
    pub const SYSTEM_THICK_MATERIAL_LIGHT: UiBlurEffectStyle = UiBlurEffectStyle(14);

    /// `UIKit.UIBlurEffect.Style.systemChromeMaterialLight`.
    pub const SYSTEM_CHROME_MATERIAL_LIGHT: UiBlurEffectStyle = UiBlurEffectStyle(15);

    /// `UIKit.UIBlurEffect.Style.systemUltraThinMaterialDark`.
    pub const SYSTEM_ULTRA_THIN_MATERIAL_DARK: UiBlurEffectStyle = UiBlurEffectStyle(16);

    /// `UIKit.UIBlurEffect.Style.systemThinMaterialDark`.
    pub const SYSTEM_THIN_MATERIAL_DARK: UiBlurEffectStyle = UiBlurEffectStyle(17);

    /// `UIKit.UIBlurEffect.Style.systemMaterialDark`.
    pub const SYSTEM_MATERIAL_DARK: UiBlurEffectStyle = UiBlurEffectStyle(18);

    /// `UIKit.UIBlurEffect.Style.systemThickMaterialDark`.
    pub const SYSTEM_THICK_MATERIAL_DARK: UiBlurEffectStyle = UiBlurEffectStyle(19);

    /// `UIKit.UIBlurEffect.Style.systemChromeMaterialDark`.
    pub const SYSTEM_CHROME_MATERIAL_DARK: UiBlurEffectStyle = UiBlurEffectStyle(20);
}

/// `UIKit.UIButton`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIButton", main_actor))]
pub struct UiButton {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiButton {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiButton {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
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

    /// The value, where `object` is a `UIKit.UIButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiButton> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiButton) -> bool {
        let _ = other;
        match self.absent {}
    }
}
