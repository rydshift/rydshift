// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.KeyEquivalent`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.KeyEquivalent"))]
pub struct KeyEquivalent {
    pub(crate) absent: Absent,
}

impl Clone for KeyEquivalent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl KeyEquivalent {
    /// `SwiftUI.KeyEquivalent.upArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "upArrow"))]
    pub fn up_arrow(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.downArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "downArrow"))]
    pub fn down_arrow(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.leftArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leftArrow"))]
    pub fn left_arrow(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.rightArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rightArrow"))]
    pub fn right_arrow(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.escape`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "escape"))]
    pub fn escape(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.delete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "delete"))]
    pub fn delete(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.deleteForward`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deleteForward"))]
    pub fn delete_forward(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.home`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "home"))]
    pub fn home(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.end`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "end"))]
    pub fn end(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.pageUp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pageUp"))]
    pub fn page_up(platform: Platform) -> KeyEquivalent {
        platform.never()
    }
}

impl KeyEquivalent {
    /// `SwiftUI.KeyEquivalent.pageDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pageDown"))]
    pub fn page_down(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.clear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "clear"))]
    pub fn clear(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.tab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tab"))]
    pub fn tab(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.space`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "space"))]
    pub fn space(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.return`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "return"))]
    pub fn return_(platform: Platform) -> KeyEquivalent {
        platform.never()
    }

    /// `SwiftUI.KeyEquivalent.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.KeyPress`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.KeyPress"))]
pub struct KeyPress {
    pub(crate) absent: Absent,
}

impl Clone for KeyPress {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl KeyPress {
    /// `SwiftUI.KeyPress.phase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phase"))]
    pub fn phase(&self) -> KeyPressPhases {
        match self.absent {}
    }

    /// `SwiftUI.KeyPress.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key"))]
    pub fn key(&self) -> KeyEquivalent {
        match self.absent {}
    }

    /// `SwiftUI.KeyPress.characters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characters"))]
    pub fn characters(&self) -> String {
        match self.absent {}
    }

    /// `SwiftUI.KeyPress.modifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifiers"))]
    pub fn modifiers(&self) -> EventModifiers {
        match self.absent {}
    }

    /// `SwiftUI.KeyPress.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `SwiftUI.KeyPress.Phases`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.KeyPress.Phases"))]
pub struct KeyPressPhases {
    pub(crate) absent: Absent,
}

impl Clone for KeyPressPhases {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
