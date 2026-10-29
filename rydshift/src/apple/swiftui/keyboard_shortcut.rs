// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `SwiftUI.LabelStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LabelStyleConfiguration")
)]
pub struct LabelStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for LabelStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LabelStyleConfiguration {
    /// `SwiftUI.LabelStyleConfiguration.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> LabelStyleConfigurationTitle {
        match self.absent {}
    }

    /// `SwiftUI.LabelStyleConfiguration.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icon"))]
    pub fn icon(&self) -> LabelStyleConfigurationIcon {
        match self.absent {}
    }
}

/// `SwiftUI.LabelStyleConfiguration.Icon`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LabelStyleConfiguration.Icon")
)]
pub struct LabelStyleConfigurationIcon {
    pub(crate) absent: Absent,
}

impl Clone for LabelStyleConfigurationIcon {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.LabelStyleConfiguration.Title`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LabelStyleConfiguration.Title")
)]
pub struct LabelStyleConfigurationTitle {
    pub(crate) absent: Absent,
}

impl Clone for LabelStyleConfigurationTitle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.LabeledContentStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LabeledContentStyleConfiguration")
)]
pub struct LabeledContentStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for LabeledContentStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
