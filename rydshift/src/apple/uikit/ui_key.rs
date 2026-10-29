// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIKey`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIKey", main_actor))]
pub struct UiKey {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiKey {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiKey> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiKey) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiKey {
    /// `UIKit.UIKey.characters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characters"))]
    pub fn characters(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIKey.charactersIgnoringModifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "charactersIgnoringModifiers")
    )]
    pub fn characters_ignoring_modifiers(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIKey.modifierFlags`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifierFlags"))]
    pub fn modifier_flags(&self) -> UiKeyModifierFlags {
        match self.absent {}
    }

    /// `UIKit.UIKey.keyCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyCode"))]
    pub fn key_code(&self) -> UiKeyboardHidUsage {
        match self.absent {}
    }

    /// `UIKit.UIKey.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiKey> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIKey.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiKey {
        main.never()
    }

    /// `UIKit.UIKey.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `UIKit.UIKeyCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIKeyCommand", main_actor)
)]
pub struct UiKeyCommand {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiKeyCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiKeyCommand {
    /// The value as a `UIKit.UICommand`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_command(&self) -> UiCommand {
        match self.absent {}
    }

    /// The value as a `UIKit.UIMenuElement`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_menu_element(&self) -> UiMenuElement {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIKeyCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiKeyCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiKeyCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiKeyCommand {
    /// `UIKit.UIKeyCommand.inputUpArrow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inputUpArrow", nonisolated)
    )]
    pub fn input_up_arrow(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.inputDownArrow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inputDownArrow", nonisolated)
    )]
    pub fn input_down_arrow(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.inputLeftArrow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inputLeftArrow", nonisolated)
    )]
    pub fn input_left_arrow(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.inputRightArrow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inputRightArrow", nonisolated)
    )]
    pub fn input_right_arrow(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.inputEscape`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inputEscape", nonisolated)
    )]
    pub fn input_escape(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.inputPageUp`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inputPageUp", nonisolated)
    )]
    pub fn input_page_up(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.inputPageDown`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inputPageDown", nonisolated)
    )]
    pub fn input_page_down(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.inputHome`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inputHome", nonisolated)
    )]
    pub fn input_home(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.inputEnd`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inputEnd", nonisolated)
    )]
    pub fn input_end(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UIKeyCommand.f1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f1", nonisolated))]
    pub fn f1(platform: Platform) -> String {
        platform.never()
    }
}
