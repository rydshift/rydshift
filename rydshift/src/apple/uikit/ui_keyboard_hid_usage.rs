// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIKeyboardHIDUsage`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIKeyboardHIDUsage"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiKeyboardHidUsage {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardErrorRollOver"))]
    KeyboardErrorRollOver,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardPOSTFail"))]
    KeyboardPostFail,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardErrorUndefined"))]
    KeyboardErrorUndefined,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardA"))]
    KeyboardA,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardB"))]
    KeyboardB,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardC"))]
    KeyboardC,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardD"))]
    KeyboardD,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardE"))]
    KeyboardE,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF"))]
    KeyboardF,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardG"))]
    KeyboardG,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardH"))]
    KeyboardH,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardI"))]
    KeyboardI,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardJ"))]
    KeyboardJ,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardK"))]
    KeyboardK,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardL"))]
    KeyboardL,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardM"))]
    KeyboardM,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardN"))]
    KeyboardN,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardO"))]
    KeyboardO,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardP"))]
    KeyboardP,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardQ"))]
    KeyboardQ,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardR"))]
    KeyboardR,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardS"))]
    KeyboardS,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardT"))]
    KeyboardT,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardU"))]
    KeyboardU,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardV"))]
    KeyboardV,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardW"))]
    KeyboardW,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardX"))]
    KeyboardX,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardY"))]
    KeyboardY,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardZ"))]
    KeyboardZ,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboard1"))]
    Keyboard1,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboard2"))]
    Keyboard2,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboard3"))]
    Keyboard3,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboard4"))]
    Keyboard4,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboard5"))]
    Keyboard5,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboard6"))]
    Keyboard6,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboard7"))]
    Keyboard7,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboard8"))]
    Keyboard8,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboard9"))]
    Keyboard9,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboard0"))]
    Keyboard0,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardReturnOrEnter"))]
    KeyboardReturnOrEnter,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardEscape"))]
    KeyboardEscape,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardDeleteOrBackspace"))]
    KeyboardDeleteOrBackspace,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardTab"))]
    KeyboardTab,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardSpacebar"))]
    KeyboardSpacebar,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardHyphen"))]
    KeyboardHyphen,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardEqualSign"))]
    KeyboardEqualSign,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardOpenBracket"))]
    KeyboardOpenBracket,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardCloseBracket"))]
    KeyboardCloseBracket,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardBackslash"))]
    KeyboardBackslash,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardNonUSPound"))]
    KeyboardNonUsPound,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardSemicolon"))]
    KeyboardSemicolon,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardQuote"))]
    KeyboardQuote,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardGraveAccentAndTilde"))]
    KeyboardGraveAccentAndTilde,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardComma"))]
    KeyboardComma,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardPeriod"))]
    KeyboardPeriod,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardSlash"))]
    KeyboardSlash,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardCapsLock"))]
    KeyboardCapsLock,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF1"))]
    KeyboardF1,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF2"))]
    KeyboardF2,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF3"))]
    KeyboardF3,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF4"))]
    KeyboardF4,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF5"))]
    KeyboardF5,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF6"))]
    KeyboardF6,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF7"))]
    KeyboardF7,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF8"))]
    KeyboardF8,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF9"))]
    KeyboardF9,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF10"))]
    KeyboardF10,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF11"))]
    KeyboardF11,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF12"))]
    KeyboardF12,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardPrintScreen"))]
    KeyboardPrintScreen,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardScrollLock"))]
    KeyboardScrollLock,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardPause"))]
    KeyboardPause,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardInsert"))]
    KeyboardInsert,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardHome"))]
    KeyboardHome,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardPageUp"))]
    KeyboardPageUp,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardDeleteForward"))]
    KeyboardDeleteForward,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardEnd"))]
    KeyboardEnd,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardPageDown"))]
    KeyboardPageDown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardRightArrow"))]
    KeyboardRightArrow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLeftArrow"))]
    KeyboardLeftArrow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardDownArrow"))]
    KeyboardDownArrow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardUpArrow"))]
    KeyboardUpArrow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypadNumLock"))]
    KeypadNumLock,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypadSlash"))]
    KeypadSlash,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypadAsterisk"))]
    KeypadAsterisk,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypadHyphen"))]
    KeypadHyphen,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypadPlus"))]
    KeypadPlus,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypadEnter"))]
    KeypadEnter,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypad1"))]
    Keypad1,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypad2"))]
    Keypad2,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypad3"))]
    Keypad3,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypad4"))]
    Keypad4,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypad5"))]
    Keypad5,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypad6"))]
    Keypad6,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypad7"))]
    Keypad7,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypad8"))]
    Keypad8,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypad9"))]
    Keypad9,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypad0"))]
    Keypad0,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypadPeriod"))]
    KeypadPeriod,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardNonUSBackslash"))]
    KeyboardNonUsBackslash,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardApplication"))]
    KeyboardApplication,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardPower"))]
    KeyboardPower,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypadEqualSign"))]
    KeypadEqualSign,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF13"))]
    KeyboardF13,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF14"))]
    KeyboardF14,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF15"))]
    KeyboardF15,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF16"))]
    KeyboardF16,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF17"))]
    KeyboardF17,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF18"))]
    KeyboardF18,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF19"))]
    KeyboardF19,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF20"))]
    KeyboardF20,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF21"))]
    KeyboardF21,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF22"))]
    KeyboardF22,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF23"))]
    KeyboardF23,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardF24"))]
    KeyboardF24,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardExecute"))]
    KeyboardExecute,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardHelp"))]
    KeyboardHelp,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardMenu"))]
    KeyboardMenu,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardSelect"))]
    KeyboardSelect,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardStop"))]
    KeyboardStop,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardAgain"))]
    KeyboardAgain,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardUndo"))]
    KeyboardUndo,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardCut"))]
    KeyboardCut,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardCopy"))]
    KeyboardCopy,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardPaste"))]
    KeyboardPaste,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardFind"))]
    KeyboardFind,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardMute"))]
    KeyboardMute,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardVolumeUp"))]
    KeyboardVolumeUp,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardVolumeDown"))]
    KeyboardVolumeDown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLockingCapsLock"))]
    KeyboardLockingCapsLock,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLockingNumLock"))]
    KeyboardLockingNumLock,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLockingScrollLock"))]
    KeyboardLockingScrollLock,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypadComma"))]
    KeypadComma,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keypadEqualSignAS400"))]
    KeypadEqualSignAs400,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardInternational1"))]
    KeyboardInternational1,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardInternational2"))]
    KeyboardInternational2,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardInternational3"))]
    KeyboardInternational3,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardInternational4"))]
    KeyboardInternational4,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardInternational5"))]
    KeyboardInternational5,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardInternational6"))]
    KeyboardInternational6,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardInternational7"))]
    KeyboardInternational7,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardInternational8"))]
    KeyboardInternational8,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardInternational9"))]
    KeyboardInternational9,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLANG1"))]
    KeyboardLang1,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLANG2"))]
    KeyboardLang2,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLANG3"))]
    KeyboardLang3,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLANG4"))]
    KeyboardLang4,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLANG5"))]
    KeyboardLang5,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLANG6"))]
    KeyboardLang6,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLANG7"))]
    KeyboardLang7,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLANG8"))]
    KeyboardLang8,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLANG9"))]
    KeyboardLang9,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardAlternateErase"))]
    KeyboardAlternateErase,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardSysReqOrAttention"))]
    KeyboardSysReqOrAttention,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardCancel"))]
    KeyboardCancel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardClear"))]
    KeyboardClear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardPrior"))]
    KeyboardPrior,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardReturn"))]
    KeyboardReturn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardSeparator"))]
    KeyboardSeparator,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardOut"))]
    KeyboardOut,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardOper"))]
    KeyboardOper,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardClearOrAgain"))]
    KeyboardClearOrAgain,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardCrSelOrProps"))]
    KeyboardCrSelOrProps,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardExSel"))]
    KeyboardExSel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLeftControl"))]
    KeyboardLeftControl,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLeftShift"))]
    KeyboardLeftShift,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLeftAlt"))]
    KeyboardLeftAlt,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardLeftGUI"))]
    KeyboardLeftGui,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardRightControl"))]
    KeyboardRightControl,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardRightShift"))]
    KeyboardRightShift,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardRightAlt"))]
    KeyboardRightAlt,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboardRightGUI"))]
    KeyboardRightGui,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboard_Reserved"))]
    KeyboardReserved,
}
