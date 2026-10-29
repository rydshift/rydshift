// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAlertControllerStyle {
    /// `UIKit.UIAlertController.Style.actionSheet`.
    pub const ACTION_SHEET: UiAlertControllerStyle = UiAlertControllerStyle(0);

    /// `UIKit.UIAlertController.Style.alert`.
    pub const ALERT: UiAlertControllerStyle = UiAlertControllerStyle(1);
}

/// `any UIKit.UIAlertViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIAlertViewDelegate", main_actor)
)]
pub struct AnyUiAlertViewDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiAlertViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiAlertViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiAlertViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiAlertViewDelegate {
    /// An object that conforms to `UIKit.UIAlertViewDelegate` by `value`'s impl of `UiAlertViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiAlertViewDelegate>(main: MainThread, value: T) -> AnyUiAlertViewDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIAlertViewDelegate`, which a type conforms to through an adapter: `AnyUiAlertViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UIAlertViewDelegate"))]
pub trait UiAlertViewDelegate: Sized + 'static {}

/// `UIKit.UIAlertViewStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIAlertViewStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAlertViewStyle(pub isize);

impl UiAlertViewStyle {
    /// `UIKit.UIAlertViewStyle.default`.
    pub const DEFAULT: UiAlertViewStyle = UiAlertViewStyle(0);

    /// `UIKit.UIAlertViewStyle.secureTextInput`.
    pub const SECURE_TEXT_INPUT: UiAlertViewStyle = UiAlertViewStyle(1);

    /// `UIKit.UIAlertViewStyle.plainTextInput`.
    pub const PLAIN_TEXT_INPUT: UiAlertViewStyle = UiAlertViewStyle(2);

    /// `UIKit.UIAlertViewStyle.loginAndPasswordInput`.
    pub const LOGIN_AND_PASSWORD_INPUT: UiAlertViewStyle = UiAlertViewStyle(3);
}

/// `any UIKit.UIAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIAppearance", main_actor)
)]
pub struct AnyUiAppearance {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiAppearance {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIAppearanceContainer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIAppearanceContainer", main_actor)
)]
pub struct AnyUiAppearanceContainer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiAppearanceContainer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiAppearanceContainer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiAppearanceContainer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiAppearanceContainer {
    /// An object that conforms to `UIKit.UIAppearanceContainer` by `value`'s impl of `UiAppearanceContainer`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiAppearanceContainer>(main: MainThread, value: T) -> AnyUiAppearanceContainer {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIAppearanceContainer`, which a type conforms to through an adapter: `AnyUiAppearanceContainer::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIAppearanceContainer")
)]
pub trait UiAppearanceContainer: Sized + 'static {}

/// `UIKit.UIApplication`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIApplication", main_actor)
)]
pub struct UiApplication {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiApplication {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiApplication {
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

    /// The value, where `object` is a `UIKit.UIApplication`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiApplication> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiApplication) -> bool {
        let _ = other;
        match self.absent {}
    }
}
