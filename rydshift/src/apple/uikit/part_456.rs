// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextView {
    /// Sets `UIKit.UITextView.pasteDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pasteDelegate", set))]
    pub fn set_paste_delegate(&self, value: Option<&AnyUiTextPasteDelegate>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UITextView.BorderStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITextView.BorderStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextViewBorderStyle(pub isize);

impl UiTextViewBorderStyle {
    /// `UIKit.UITextView.BorderStyle.none`.
    pub const NONE: UiTextViewBorderStyle = UiTextViewBorderStyle(0);
}

/// `any UIKit.UITextViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextViewDelegate", main_actor)
)]
pub struct AnyUiTextViewDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTextViewDelegate {
    /// An object that conforms to `UIKit.UITextViewDelegate` by `value`'s impl of `UiTextViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTextViewDelegate>(main: MainThread, value: T) -> AnyUiTextViewDelegate {
        let _ = value;
        main.never()
    }
}
