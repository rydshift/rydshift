// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiKeyboardLayoutGuide {
    /// `UIKit.UIKeyboardLayoutGuide.followsUndockedKeyboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "followsUndockedKeyboard"))]
    pub fn follows_undocked_keyboard(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyboardLayoutGuide.followsUndockedKeyboard`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "followsUndockedKeyboard", set)
    )]
    pub fn set_follows_undocked_keyboard(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIKeyboardLayoutGuide.usesBottomSafeArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesBottomSafeArea"))]
    pub fn uses_bottom_safe_area(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyboardLayoutGuide.usesBottomSafeArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesBottomSafeArea", set))]
    pub fn set_uses_bottom_safe_area(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIKeyboardLayoutGuide.keyboardDismissPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyboardDismissPadding"))]
    pub fn keyboard_dismiss_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIKeyboardLayoutGuide.keyboardDismissPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "keyboardDismissPadding", set)
    )]
    pub fn set_keyboard_dismiss_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIKeyboardLayoutGuide.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiKeyboardLayoutGuide> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIKeyboardLayoutGuide.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiKeyboardLayoutGuide {
        main.never()
    }
}

/// `UIKit.UIKeyboardType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIKeyboardType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiKeyboardType(pub isize);

impl UiKeyboardType {
    /// `UIKit.UIKeyboardType.default`.
    pub const DEFAULT: UiKeyboardType = UiKeyboardType(0);

    /// `UIKit.UIKeyboardType.asciiCapable`.
    pub const ASCII_CAPABLE: UiKeyboardType = UiKeyboardType(1);

    /// `UIKit.UIKeyboardType.numbersAndPunctuation`.
    pub const NUMBERS_AND_PUNCTUATION: UiKeyboardType = UiKeyboardType(2);

    /// `UIKit.UIKeyboardType.URL`.
    pub const URL: UiKeyboardType = UiKeyboardType(3);

    /// `UIKit.UIKeyboardType.numberPad`.
    pub const NUMBER_PAD: UiKeyboardType = UiKeyboardType(4);

    /// `UIKit.UIKeyboardType.phonePad`.
    pub const PHONE_PAD: UiKeyboardType = UiKeyboardType(5);

    /// `UIKit.UIKeyboardType.namePhonePad`.
    pub const NAME_PHONE_PAD: UiKeyboardType = UiKeyboardType(6);

    /// `UIKit.UIKeyboardType.emailAddress`.
    pub const EMAIL_ADDRESS: UiKeyboardType = UiKeyboardType(7);

    /// `UIKit.UIKeyboardType.decimalPad`.
    pub const DECIMAL_PAD: UiKeyboardType = UiKeyboardType(8);

    /// `UIKit.UIKeyboardType.twitter`.
    pub const TWITTER: UiKeyboardType = UiKeyboardType(9);

    /// `UIKit.UIKeyboardType.webSearch`.
    pub const WEB_SEARCH: UiKeyboardType = UiKeyboardType(10);

    /// `UIKit.UIKeyboardType.asciiCapableNumberPad`.
    pub const ASCII_CAPABLE_NUMBER_PAD: UiKeyboardType = UiKeyboardType(11);
}

/// `UIKit.UILabel`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UILabel", main_actor))]
pub struct UiLabel {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiLabel {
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

    /// The value, where `object` is a `UIKit.UILabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiLabel> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiLabel) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiLabel {
    /// `UIKit.UILabel.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text", set))]
    pub fn set_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<UiFont> {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&UiFont>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor"))]
    pub fn text_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor", set))]
    pub fn set_text_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.preferredVibrancy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredVibrancy"))]
    pub fn preferred_vibrancy(&self) -> UiLabelVibrancy {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.preferredVibrancy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredVibrancy", set))]
    pub fn set_preferred_vibrancy(&self, value: UiLabelVibrancy) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.shadowColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowColor"))]
    pub fn shadow_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.shadowColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowColor", set))]
    pub fn set_shadow_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}
