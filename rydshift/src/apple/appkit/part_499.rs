// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsToolbarItemIdentifier {
    /// `AppKit.NSToolbarItem.Identifier.inspectorTrackingSeparator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inspectorTrackingSeparator", main_actor)
    )]
    pub fn inspector_tracking_separator(main: MainThread) -> NsToolbarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: &str) -> NsToolbarItemIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSToolbarItem.Identifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsToolbarItemIdentifier {
        let _ = raw_value;
        main.never()
    }
}

/// `any AppKit.NSToolbarItemValidation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSToolbarItemValidation")
)]
pub struct AnyNsToolbarItemValidation {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsToolbarItemValidation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsToolbarItemValidation {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsToolbarItemValidation) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsToolbarItemValidation {
    /// An object that conforms to `AppKit.NSToolbarItemValidation` by `value`'s impl of `NsToolbarItemValidation`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsToolbarItemValidation>(
        main: MainThread,
        value: T,
    ) -> AnyNsToolbarItemValidation {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSToolbarItemValidation`, which a type conforms to through an adapter: `AnyNsToolbarItemValidation::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSToolbarItemValidation")
)]
pub trait NsToolbarItemValidation: Sized + 'static {
    /// `AppKit.NSToolbarItemValidation.validateToolbarItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "validateToolbarItem(_:)")
    )]
    fn validate_toolbar_item(&self, main: MainThread, item: NsToolbarItem) -> bool;
}

/// `AppKit.NSToolbarItem.VisibilityPriority`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSToolbarItem.VisibilityPriority")
)]
pub struct NsToolbarItemVisibilityPriority {
    pub(crate) absent: Absent,
}

impl Clone for NsToolbarItemVisibilityPriority {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsToolbarItemVisibilityPriority {
    /// `AppKit.NSToolbarItem.VisibilityPriority.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: isize) -> NsToolbarItemVisibilityPriority {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSToolbarItem.VisibilityPriority.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> NsToolbarItemVisibilityPriority {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSToolbarItem.VisibilityPriority.standard`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "standard", main_actor)
    )]
    pub fn standard(main: MainThread) -> NsToolbarItemVisibilityPriority {
        main.never()
    }

    /// `AppKit.NSToolbarItem.VisibilityPriority.low`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "low", main_actor))]
    pub fn low(main: MainThread) -> NsToolbarItemVisibilityPriority {
        main.never()
    }

    /// `AppKit.NSToolbarItem.VisibilityPriority.high`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "high", main_actor))]
    pub fn high(main: MainThread) -> NsToolbarItemVisibilityPriority {
        main.never()
    }

    /// `AppKit.NSToolbarItem.VisibilityPriority.user`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "user", main_actor))]
    pub fn user(main: MainThread) -> NsToolbarItemVisibilityPriority {
        main.never()
    }
}

/// `AppKit.NSToolbarUserInfoKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSToolbarUserInfoKey")
)]
pub struct NsToolbarUserInfoKey {
    pub(crate) absent: Absent,
}

impl Clone for NsToolbarUserInfoKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsToolbarUserInfoKey {
    /// `AppKit.NSToolbarUserInfoKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsToolbarUserInfoKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSToolbarUserInfoKey.itemKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "itemKey"))]
    pub fn item_key(platform: Platform) -> NsToolbarUserInfoKey {
        platform.never()
    }

    /// `AppKit.NSToolbarUserInfoKey.newIndexKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "newIndexKey"))]
    pub fn new_index_key(platform: Platform) -> NsToolbarUserInfoKey {
        platform.never()
    }
}

/// `AppKit.NSTouch`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTouch"))]
pub struct NsTouch {
    pub(crate) absent: Absent,
}

impl Clone for NsTouch {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTouch {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTouch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTouch> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTouch) -> bool {
        let _ = other;
        match self.absent {}
    }
}
