// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsHelpManager {
    /// `AppKit.NSHelpManager.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(main: MainThread) -> NsHelpManager {
        main.never()
    }

    /// `AppKit.NSHelpManager.isContextHelpModeActive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isContextHelpModeActive")
    )]
    pub fn is_context_help_mode_active(main: MainThread) -> bool {
        main.never()
    }

    /// Sets `AppKit.NSHelpManager.isContextHelpModeActive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isContextHelpModeActive", set)
    )]
    pub fn set_is_context_help_mode_active(main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }

    /// `AppKit.NSHelpManager.setContextHelp(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setContextHelp(_:for:)"))]
    pub fn set_context_help(&self, attr_string: &NsAttributedString, object: &NsObject) {
        let _ = (attr_string, object);
        match self.absent {}
    }

    /// `AppKit.NSHelpManager.removeContextHelp(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeContextHelp(for:)"))]
    pub fn remove_context_help(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSHelpManager.contextHelp(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contextHelp(for:)"))]
    pub fn context_help(&self, object: &NsObject) -> Option<NsAttributedString> {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSHelpManager.showContextHelp(for:locationHint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "showContextHelp(for:locationHint:)")
    )]
    pub fn show_context_help(&self, object: &NsObject, pt: CgPoint) -> bool {
        let _ = (object, pt);
        match self.absent {}
    }

    /// `AppKit.NSHelpManager.registerBooks(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "registerBooks(in:)"))]
    pub fn register_books(&self, bundle: &Bundle) -> bool {
        let _ = bundle;
        match self.absent {}
    }

    /// `AppKit.NSHelpManager.contextHelpModeDidActivateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "contextHelpModeDidActivateNotification")
    )]
    pub fn context_help_mode_did_activate_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSHelpManager.contextHelpModeDidDeactivateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "contextHelpModeDidDeactivateNotification")
    )]
    pub fn context_help_mode_did_deactivate_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

impl NsHelpManager {
    /// `AppKit.NSHelpManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsHelpManager {
        main.never()
    }
}

/// `AppKit.NSHorizontalDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSHorizontalDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsHorizontalDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
}

/// `AppKit.NSHorizontalDirection.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSHorizontalDirection.Set")
)]
pub struct NsHorizontalDirectionSet {
    pub(crate) absent: Absent,
}

impl Clone for NsHorizontalDirectionSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsHorizontalDirectionSet {
    /// `AppKit.NSHorizontalDirection.Set.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "left"))]
    pub fn left(platform: Platform) -> NsHorizontalDirectionSet {
        platform.never()
    }

    /// `AppKit.NSHorizontalDirection.Set.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "right"))]
    pub fn right(platform: Platform) -> NsHorizontalDirectionSet {
        platform.never()
    }

    /// `AppKit.NSHorizontalDirection.Set.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> NsHorizontalDirectionSet {
        platform.never()
    }

    /// `AppKit.NSHorizontalDirection.Set.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, direction: NsHorizontalDirection) -> NsHorizontalDirectionSet {
        let _ = direction;
        platform.never()
    }

    /// `AppKit.NSHorizontalDirection.Set.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, member: NsHorizontalDirection) -> bool {
        let _ = member;
        match self.absent {}
    }

    /// `AppKit.NSHorizontalDirection.Set.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(&mut self, member: NsHorizontalDirection) -> Option<NsHorizontalDirection> {
        let _ = member;
        match self.absent {}
    }

    /// `AppKit.NSHorizontalDirection.Set.update(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(with:)"))]
    pub fn update(&mut self, new_member: NsHorizontalDirection) -> Option<NsHorizontalDirection> {
        let _ = new_member;
        match self.absent {}
    }
}

/// `any AppKit.NSIgnoreMisspelledWords`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSIgnoreMisspelledWords")
)]
pub struct AnyNsIgnoreMisspelledWords {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsIgnoreMisspelledWords {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsIgnoreMisspelledWords {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsIgnoreMisspelledWords) -> bool {
        let _ = other;
        match self.absent {}
    }
}
