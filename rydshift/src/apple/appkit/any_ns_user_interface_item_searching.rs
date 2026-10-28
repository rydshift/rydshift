// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSUserInterfaceItemSearching`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSUserInterfaceItemSearching")
)]
pub struct AnyNsUserInterfaceItemSearching {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsUserInterfaceItemSearching {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsUserInterfaceItemSearching {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsUserInterfaceItemSearching) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSUserInterfaceLayoutDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSUserInterfaceLayoutDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsUserInterfaceLayoutDirection(pub isize);

impl NsUserInterfaceLayoutDirection {
    /// `AppKit.NSUserInterfaceLayoutDirection.leftToRight`.
    pub const LEFT_TO_RIGHT: NsUserInterfaceLayoutDirection = NsUserInterfaceLayoutDirection(0);

    /// `AppKit.NSUserInterfaceLayoutDirection.rightToLeft`.
    pub const RIGHT_TO_LEFT: NsUserInterfaceLayoutDirection = NsUserInterfaceLayoutDirection(1);
}

/// `AppKit.NSUserInterfaceLayoutOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSUserInterfaceLayoutOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsUserInterfaceLayoutOrientation(pub isize);

impl NsUserInterfaceLayoutOrientation {
    /// `AppKit.NSUserInterfaceLayoutOrientation.horizontal`.
    pub const HORIZONTAL: NsUserInterfaceLayoutOrientation = NsUserInterfaceLayoutOrientation(0);

    /// `AppKit.NSUserInterfaceLayoutOrientation.vertical`.
    pub const VERTICAL: NsUserInterfaceLayoutOrientation = NsUserInterfaceLayoutOrientation(1);
}

/// `any AppKit.NSUserInterfaceValidations`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSUserInterfaceValidations")
)]
pub struct AnyNsUserInterfaceValidations {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsUserInterfaceValidations {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsUserInterfaceValidations {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsUserInterfaceValidations) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsUserInterfaceValidations {
    /// An object that conforms to `AppKit.NSUserInterfaceValidations` by `value`'s impl of `NsUserInterfaceValidations`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsUserInterfaceValidations>(
        main: MainThread,
        value: T,
    ) -> AnyNsUserInterfaceValidations {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSUserInterfaceValidations`, which a type conforms to through an adapter: `AnyNsUserInterfaceValidations::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSUserInterfaceValidations")
)]
pub trait NsUserInterfaceValidations: Sized + 'static {
    /// `AppKit.NSUserInterfaceValidations.validateUserInterfaceItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "validateUserInterfaceItem(_:)")
    )]
    fn validate_user_interface_item(
        &self,
        main: MainThread,
        item: AnyNsValidatedUserInterfaceItem,
    ) -> bool;
}

/// `any AppKit.NSValidatedUserInterfaceItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSValidatedUserInterfaceItem")
)]
pub struct AnyNsValidatedUserInterfaceItem {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsValidatedUserInterfaceItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsValidatedUserInterfaceItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsValidatedUserInterfaceItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSVerticalDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSVerticalDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsVerticalDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "up"))]
    Up,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "down"))]
    Down,
}

/// `AppKit.NSVerticalDirection.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSVerticalDirection.Set")
)]
pub struct NsVerticalDirectionSet {
    pub(crate) absent: Absent,
}

impl Clone for NsVerticalDirectionSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsVerticalDirectionSet {
    /// `AppKit.NSVerticalDirection.Set.up`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "up"))]
    pub fn up(platform: Platform) -> NsVerticalDirectionSet {
        platform.never()
    }

    /// `AppKit.NSVerticalDirection.Set.down`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "down"))]
    pub fn down(platform: Platform) -> NsVerticalDirectionSet {
        platform.never()
    }

    /// `AppKit.NSVerticalDirection.Set.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> NsVerticalDirectionSet {
        platform.never()
    }

    /// `AppKit.NSVerticalDirection.Set.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, direction: NsVerticalDirection) -> NsVerticalDirectionSet {
        let _ = direction;
        platform.never()
    }

    /// `AppKit.NSVerticalDirection.Set.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, member: NsVerticalDirection) -> bool {
        let _ = member;
        match self.absent {}
    }

    /// `AppKit.NSVerticalDirection.Set.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(&mut self, member: NsVerticalDirection) -> Option<NsVerticalDirection> {
        let _ = member;
        match self.absent {}
    }

    /// `AppKit.NSVerticalDirection.Set.update(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(with:)"))]
    pub fn update(&mut self, new_member: NsVerticalDirection) -> Option<NsVerticalDirection> {
        let _ = new_member;
        match self.absent {}
    }
}
