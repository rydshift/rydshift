// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.NSTextContentStorageDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSTextContentStorageDelegate")
)]
pub struct AnyNsTextContentStorageDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextContentStorageDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextContentStorageDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextContentStorageDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTextContentStorageDelegate {
    /// An object that conforms to `UIKit.NSTextContentStorageDelegate` by `value`'s impl of `NsTextContentStorageDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTextContentStorageDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsTextContentStorageDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.NSTextContentStorageDelegate`, which a type conforms to through an adapter: `AnyNsTextContentStorageDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.NSTextContentStorageDelegate")
)]
pub trait NsTextContentStorageDelegate: Sized + 'static {}

/// `UIKit.NSTextElement`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextElement"))]
pub struct NsTextElement {
    pub(crate) absent: Absent,
}

impl Clone for NsTextElement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextElement {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextElement> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextElement) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextElement {
    /// `UIKit.NSTextElement.init(textContentManager:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textContentManager:)"))]
    pub fn with_text_content_manager(
        platform: Platform,
        text_content_manager: Option<&NsTextContentManager>,
    ) -> NsTextElement {
        let _ = text_content_manager;
        platform.never()
    }

    /// `UIKit.NSTextElement.textContentManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentManager"))]
    pub fn text_content_manager(&self) -> Option<NsTextContentManager> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextElement.textContentManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentManager", set))]
    pub fn set_text_content_manager(&self, value: Option<&NsTextContentManager>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextElement.elementRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "elementRange"))]
    pub fn element_range(&self) -> Option<NsTextRange> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextElement.elementRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "elementRange", set))]
    pub fn set_element_range(&self, value: Option<&NsTextRange>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextElement.childElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childElements"))]
    pub fn child_elements(&self) -> Vec<NsTextElement> {
        match self.absent {}
    }

    /// `UIKit.NSTextElement.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<NsTextElement> {
        match self.absent {}
    }

    /// `UIKit.NSTextElement.isRepresentedElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRepresentedElement"))]
    pub fn is_represented_element(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSTextElement.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextElement {
        platform.never()
    }
}

/// `any UIKit.NSTextElementProvider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSTextElementProvider")
)]
pub struct AnyNsTextElementProvider {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextElementProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextElementProvider {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextElementProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.NSTextLayoutFragment`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextLayoutFragment"))]
pub struct NsTextLayoutFragment {
    pub(crate) absent: Absent,
}

impl Clone for NsTextLayoutFragment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextLayoutFragment {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextLayoutFragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextLayoutFragment> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextLayoutFragment) -> bool {
        let _ = other;
        match self.absent {}
    }
}
