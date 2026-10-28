// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIKeyboardLayoutGuide`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIKeyboardLayoutGuide", main_actor)
)]
pub struct UiKeyboardLayoutGuide {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiKeyboardLayoutGuide {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiKeyboardLayoutGuide {
    /// The value as a `UIKit.UITrackingLayoutGuide`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_tracking_layout_guide(&self) -> UiTrackingLayoutGuide {
        match self.absent {}
    }

    /// The value as a `UIKit.UILayoutGuide`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_layout_guide(&self) -> UiLayoutGuide {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIKeyboardLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiKeyboardLayoutGuide> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiKeyboardLayoutGuide) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIKeyboardType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiKeyboardType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "asciiCapable"))]
    AsciiCapable,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "numbersAndPunctuation"))]
    NumbersAndPunctuation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "URL"))]
    Url,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "numberPad"))]
    NumberPad,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "phonePad"))]
    PhonePad,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "namePhonePad"))]
    NamePhonePad,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "emailAddress"))]
    EmailAddress,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "decimalPad"))]
    DecimalPad,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "twitter"))]
    Twitter,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "webSearch"))]
    WebSearch,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "asciiCapableNumberPad"))]
    AsciiCapableNumberPad,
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
