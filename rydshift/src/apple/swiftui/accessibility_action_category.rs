// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.AccessibilityActionCategory`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessibilityActionCategory")
)]
pub struct AccessibilityActionCategory {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityActionCategory {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessibilityActionCategory {
    /// `SwiftUI.AccessibilityActionCategory.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> AccessibilityActionCategory {
        platform.never()
    }

    /// `SwiftUI.AccessibilityActionCategory.edit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "edit"))]
    pub fn edit(platform: Platform) -> AccessibilityActionCategory {
        platform.never()
    }

    /// `SwiftUI.AccessibilityActionCategory.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_text(platform: Platform, name: &Text) -> AccessibilityActionCategory {
        let _ = name;
        platform.never()
    }

    /// `SwiftUI.AccessibilityActionCategory.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_localized_string_key(
        platform: Platform,
        name_key: &LocalizedStringKey,
    ) -> AccessibilityActionCategory {
        let _ = name_key;
        platform.never()
    }

    /// `SwiftUI.AccessibilityActionCategory.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_localized_string_resource(
        platform: Platform,
        name_resource: &LocalizedStringResource,
    ) -> AccessibilityActionCategory {
        let _ = name_resource;
        platform.never()
    }
}

/// `SwiftUI.AccessibilityActionKind`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessibilityActionKind")
)]
pub struct AccessibilityActionKind {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityActionKind {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessibilityActionKind {
    /// `SwiftUI.AccessibilityActionKind.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> AccessibilityActionKind {
        platform.never()
    }

    /// `SwiftUI.AccessibilityActionKind.escape`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "escape"))]
    pub fn escape(platform: Platform) -> AccessibilityActionKind {
        platform.never()
    }

    /// `SwiftUI.AccessibilityActionKind.delete`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "delete", available = "macOS 15.0")
    )]
    pub fn delete(platform: Platform) -> AccessibilityActionKind {
        platform.never()
    }

    /// `SwiftUI.AccessibilityActionKind.showMenu`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showMenu", available = "macOS 15.0")
    )]
    pub fn show_menu(platform: Platform) -> AccessibilityActionKind {
        platform.never()
    }

    /// `SwiftUI.AccessibilityActionKind.init(named:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(named:)"))]
    pub fn with_named(platform: Platform, name: &Text) -> AccessibilityActionKind {
        let _ = name;
        platform.never()
    }

    /// `SwiftUI.AccessibilityActionKind.magicTap`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "magicTap",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn magic_tap(platform: Platform) -> AccessibilityActionKind {
        platform.never()
    }
}

/// `SwiftUI.AccessibilityAdjustmentDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUI.AccessibilityAdjustmentDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AccessibilityAdjustmentDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "increment"))]
    Increment,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "decrement"))]
    Decrement,
}

/// `SwiftUI.AccessibilityAttachmentModifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessibilityAttachmentModifier")
)]
pub struct AccessibilityAttachmentModifier {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityAttachmentModifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.AccessibilityChildBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessibilityChildBehavior")
)]
pub struct AccessibilityChildBehavior {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityChildBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessibilityChildBehavior {
    /// `SwiftUI.AccessibilityChildBehavior.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityChildBehavior.ignore`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ignore"))]
    pub fn ignore(platform: Platform) -> AccessibilityChildBehavior {
        platform.never()
    }

    /// `SwiftUI.AccessibilityChildBehavior.contain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contain"))]
    pub fn contain(platform: Platform) -> AccessibilityChildBehavior {
        platform.never()
    }

    /// `SwiftUI.AccessibilityChildBehavior.combine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "combine"))]
    pub fn combine(platform: Platform) -> AccessibilityChildBehavior {
        platform.never()
    }
}

/// `SwiftUICore.AccessibilityCustomContentKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.AccessibilityCustomContentKey")
)]
pub struct AccessibilityCustomContentKey {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityCustomContentKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
