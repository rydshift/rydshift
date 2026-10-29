// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl KeyPressPhases {
    /// `SwiftUI.KeyPress.Phases.down`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "down"))]
    pub fn down(platform: Platform) -> KeyPressPhases {
        platform.never()
    }

    /// `SwiftUI.KeyPress.Phases.repeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "repeat"))]
    pub fn repeat(platform: Platform) -> KeyPressPhases {
        platform.never()
    }

    /// `SwiftUI.KeyPress.Phases.up`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "up"))]
    pub fn up(platform: Platform) -> KeyPressPhases {
        platform.never()
    }

    /// `SwiftUI.KeyPress.Phases.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> KeyPressPhases {
        platform.never()
    }

    /// `SwiftUI.KeyPress.Phases.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `SwiftUI.KeyPress.Phases.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.KeyPress.Phases.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> KeyPressPhases {
        let _ = raw_value;
        platform.never()
    }
}

/// `SwiftUI.KeyPress.Result`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.KeyPress.Result"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum KeyPressResult {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "handled"))]
    Handled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ignored"))]
    Ignored,
}

/// `SwiftUI.KeyboardShortcut`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.KeyboardShortcut"))]
pub struct KeyboardShortcut {
    pub(crate) absent: Absent,
}

impl Clone for KeyboardShortcut {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl KeyboardShortcut {
    /// `SwiftUI.KeyboardShortcut.defaultAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultAction"))]
    pub fn default_action(platform: Platform) -> KeyboardShortcut {
        platform.never()
    }

    /// `SwiftUI.KeyboardShortcut.cancelAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cancelAction"))]
    pub fn cancel_action(platform: Platform) -> KeyboardShortcut {
        platform.never()
    }

    /// `SwiftUI.KeyboardShortcut.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key"))]
    pub fn key(&self) -> KeyEquivalent {
        match self.absent {}
    }

    /// Sets `SwiftUI.KeyboardShortcut.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key", set))]
    pub fn set_key(&mut self, value: &KeyEquivalent) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.KeyboardShortcut.modifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifiers"))]
    pub fn modifiers(&self) -> EventModifiers {
        match self.absent {}
    }

    /// Sets `SwiftUI.KeyboardShortcut.modifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifiers", set))]
    pub fn set_modifiers(&mut self, value: &EventModifiers) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.KeyboardShortcut.localization`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localization"))]
    pub fn localization(&self) -> KeyboardShortcutLocalization {
        match self.absent {}
    }

    /// Sets `SwiftUI.KeyboardShortcut.localization`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localization", set))]
    pub fn set_localization(&mut self, value: &KeyboardShortcutLocalization) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.KeyboardShortcut.init(_:modifiers:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:modifiers:)"))]
    pub fn with_modifiers(
        platform: Platform,
        key: &KeyEquivalent,
        modifiers: &EventModifiers,
    ) -> KeyboardShortcut {
        let _ = (key, modifiers);
        platform.never()
    }

    /// `SwiftUI.KeyboardShortcut.init(_:modifiers:localization:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:modifiers:localization:)")
    )]
    pub fn with_modifiers_localization(
        platform: Platform,
        key: &KeyEquivalent,
        modifiers: &EventModifiers,
        localization: &KeyboardShortcutLocalization,
    ) -> KeyboardShortcut {
        let _ = (key, modifiers, localization);
        platform.never()
    }
}

impl KeyboardShortcut {
    /// `SwiftUI.KeyboardShortcut.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.KeyboardShortcut.Localization`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.KeyboardShortcut.Localization")
)]
pub struct KeyboardShortcutLocalization {
    pub(crate) absent: Absent,
}

impl Clone for KeyboardShortcutLocalization {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl KeyboardShortcutLocalization {
    /// `SwiftUI.KeyboardShortcut.Localization.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> KeyboardShortcutLocalization {
        platform.never()
    }

    /// `SwiftUI.KeyboardShortcut.Localization.withoutMirroring`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "withoutMirroring"))]
    pub fn without_mirroring(platform: Platform) -> KeyboardShortcutLocalization {
        platform.never()
    }

    /// `SwiftUI.KeyboardShortcut.Localization.custom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "custom"))]
    pub fn custom(platform: Platform) -> KeyboardShortcutLocalization {
        platform.never()
    }
}

/// `SwiftUI.KeyframeTimeline`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.KeyframeTimeline"))]
pub struct KeyframeTimeline<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for KeyframeTimeline<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}
