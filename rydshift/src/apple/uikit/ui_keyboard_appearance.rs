// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIKeyboardAppearance`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIKeyboardAppearance"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiKeyboardAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dark"))]
    Dark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "light"))]
    Light,
}
