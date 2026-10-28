// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputUpArrow"))]
    pub fn input_up_arrow(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputDownArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputDownArrow"))]
    pub fn input_down_arrow(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputLeftArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputLeftArrow"))]
    pub fn input_left_arrow(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputRightArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputRightArrow"))]
    pub fn input_right_arrow(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputEscape`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputEscape"))]
    pub fn input_escape(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputPageUp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputPageUp"))]
    pub fn input_page_up(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputPageDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputPageDown"))]
    pub fn input_page_down(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputHome`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputHome"))]
    pub fn input_home(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.inputEnd`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputEnd"))]
    pub fn input_end(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f1"))]
    pub fn f1(main: MainThread) -> String {
        main.never()
    }
}

impl UiKeyCommand {
    /// `UIKit.UIKeyCommand.f2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f2"))]
    pub fn f2(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f3"))]
    pub fn f3(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f4"))]
    pub fn f4(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f5"))]
    pub fn f5(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f6`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f6"))]
    pub fn f6(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f7`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f7"))]
    pub fn f7(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f8`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f8"))]
    pub fn f8(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f9`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f9"))]
    pub fn f9(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f10`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f10"))]
    pub fn f10(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIKeyCommand.f11`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f11"))]
    pub fn f11(main: MainThread) -> String {
        main.never()
    }
}
