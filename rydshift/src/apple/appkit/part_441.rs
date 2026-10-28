// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyNsTextDelegate {
    /// An object that conforms to `AppKit.NSTextDelegate` by `value`'s impl of `NsTextDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTextDelegate>(main: MainThread, value: T) -> AnyNsTextDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTextDelegate`, which a type conforms to through an adapter: `AnyNsTextDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSTextDelegate"))]
pub trait NsTextDelegate: Sized + 'static {
    optional_requirement!("textDidBeginEditing(_:)" fn text_did_begin_editing(&self, main: MainThread, notification: Notification));
    optional_requirement!("textDidChange(_:)" fn text_did_change(&self, main: MainThread, notification: Notification));
    optional_requirement!("textDidEndEditing(_:)" fn text_did_end_editing(&self, main: MainThread, notification: Notification));
    optional_requirement!("textShouldBeginEditing(_:)" fn text_should_begin_editing(&self, main: MainThread, text_object: NsText) -> bool);
    optional_requirement!("textShouldEndEditing(_:)" fn text_should_end_editing(&self, main: MainThread, text_object: NsText) -> bool);
}

/// `AppKit.NSTextElement`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextElement"))]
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

    /// The value, where `object` is a `AppKit.NSTextElement`.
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
    /// `AppKit.NSTextElement.init(textContentManager:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textContentManager:)"))]
    pub fn with_text_content_manager(
        platform: Platform,
        text_content_manager: Option<&NsTextContentManager>,
    ) -> NsTextElement {
        let _ = text_content_manager;
        platform.never()
    }

    /// `AppKit.NSTextElement.textContentManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentManager"))]
    pub fn text_content_manager(&self) -> Option<NsTextContentManager> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextElement.textContentManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentManager", set))]
    pub fn set_text_content_manager(&self, value: Option<&NsTextContentManager>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextElement.elementRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "elementRange"))]
    pub fn element_range(&self) -> Option<NsTextRange> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextElement.elementRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "elementRange", set))]
    pub fn set_element_range(&self, value: Option<&NsTextRange>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextElement.childElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childElements"))]
    pub fn child_elements(&self) -> Vec<NsTextElement> {
        match self.absent {}
    }

    /// `AppKit.NSTextElement.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<NsTextElement> {
        match self.absent {}
    }

    /// `AppKit.NSTextElement.isRepresentedElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRepresentedElement"))]
    pub fn is_represented_element(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextElement.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextElement {
        platform.never()
    }
}

/// `any AppKit.NSTextElementProvider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextElementProvider")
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

/// `AppKit.NSTextField`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextField", main_actor)
)]
pub struct NsTextField {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTextField {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTextField {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextField> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextField) -> bool {
        let _ = other;
        match self.absent {}
    }
}
