// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBezierPath {
    /// `UIKit.UIBezierPath.addClip()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addClip()"))]
    pub fn add_clip(&self) {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UIBlurEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIBlurEffect", main_actor)
)]
pub struct UiBlurEffect {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiBlurEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiBlurEffect {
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

    /// The value, where `object` is a `UIKit.UIBlurEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBlurEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBlurEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIBlurEffect.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiBlurEffectStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "extraLight"))]
    ExtraLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "light"))]
    Light,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dark"))]
    Dark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "prominent"))]
    Prominent,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemUltraThinMaterial"))]
    SystemUltraThinMaterial,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemThinMaterial"))]
    SystemThinMaterial,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemMaterial"))]
    SystemMaterial,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemThickMaterial"))]
    SystemThickMaterial,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemChromeMaterial"))]
    SystemChromeMaterial,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemUltraThinMaterialLight"))]
    SystemUltraThinMaterialLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemThinMaterialLight"))]
    SystemThinMaterialLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemMaterialLight"))]
    SystemMaterialLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemThickMaterialLight"))]
    SystemThickMaterialLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemChromeMaterialLight"))]
    SystemChromeMaterialLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemUltraThinMaterialDark"))]
    SystemUltraThinMaterialDark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemThinMaterialDark"))]
    SystemThinMaterialDark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemMaterialDark"))]
    SystemMaterialDark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemThickMaterialDark"))]
    SystemThickMaterialDark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "systemChromeMaterialDark"))]
    SystemChromeMaterialDark,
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
