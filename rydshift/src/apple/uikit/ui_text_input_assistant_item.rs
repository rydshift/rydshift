// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITextInputAssistantItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextInputAssistantItem", main_actor)
)]
pub struct UiTextInputAssistantItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextInputAssistantItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextInputAssistantItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextInputAssistantItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextInputAssistantItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextInputAssistantItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextInputAssistantItem {
    /// `UIKit.UITextInputAssistantItem.allowsHidingShortcuts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsHidingShortcuts"))]
    pub fn allows_hiding_shortcuts(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextInputAssistantItem.allowsHidingShortcuts`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsHidingShortcuts", set)
    )]
    pub fn set_allows_hiding_shortcuts(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextInputAssistantItem.leadingBarButtonGroups`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingBarButtonGroups"))]
    pub fn leading_bar_button_groups(&self) -> Vec<UiBarButtonItemGroup> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextInputAssistantItem.leadingBarButtonGroups`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "leadingBarButtonGroups", set)
    )]
    pub fn set_leading_bar_button_groups(&self, value: &[&UiBarButtonItemGroup]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextInputAssistantItem.trailingBarButtonGroups`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingBarButtonGroups"))]
    pub fn trailing_bar_button_groups(&self) -> Vec<UiBarButtonItemGroup> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextInputAssistantItem.trailingBarButtonGroups`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "trailingBarButtonGroups", set)
    )]
    pub fn set_trailing_bar_button_groups(&self, value: &[&UiBarButtonItemGroup]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextInputAssistantItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextInputAssistantItem {
        main.never()
    }
}

/// `UIKit.UITextInputContext`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITextInputContext"))]
pub struct UiTextInputContext {
    pub(crate) absent: Absent,
}

impl Clone for UiTextInputContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTextInputContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextInputContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextInputContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextInputContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextInputContext {
    /// `UIKit.UITextInputContext.isPencilInputExpected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPencilInputExpected"))]
    pub fn is_pencil_input_expected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextInputContext.isPencilInputExpected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isPencilInputExpected", set)
    )]
    pub fn set_is_pencil_input_expected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextInputContext.isDictationInputExpected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDictationInputExpected"))]
    pub fn is_dictation_input_expected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextInputContext.isDictationInputExpected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isDictationInputExpected", set)
    )]
    pub fn set_is_dictation_input_expected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextInputContext.isHardwareKeyboardInputExpected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isHardwareKeyboardInputExpected")
    )]
    pub fn is_hardware_keyboard_input_expected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextInputContext.isHardwareKeyboardInputExpected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isHardwareKeyboardInputExpected", set)
    )]
    pub fn set_is_hardware_keyboard_input_expected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextInputContext.current()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "current()"))]
    pub fn current(platform: Platform) -> Option<UiTextInputContext> {
        platform.never()
    }
}

/// `UIKit.UITextInputMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextInputMode", main_actor)
)]
pub struct UiTextInputMode {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextInputMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextInputMode {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextInputMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextInputMode> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextInputMode) -> bool {
        let _ = other;
        match self.absent {}
    }
}
