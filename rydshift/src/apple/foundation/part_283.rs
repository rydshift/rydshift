// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UndoManager {
    /// `Foundation.UndoManager.setActionUserInfoValue(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setActionUserInfoValue(_:forKey:)")
    )]
    pub fn set_action_user_info_value(
        &self,
        info: Option<&NsObject>,
        key: &UndoManagerUserInfoKey,
    ) {
        let _ = (info, key);
        match self.absent {}
    }

    /// `Foundation.UndoManager.undoMenuItemTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "undoMenuItemTitle"))]
    pub fn undo_menu_item_title(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.UndoManager.redoMenuItemTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "redoMenuItemTitle"))]
    pub fn redo_menu_item_title(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.UndoManager.undoMenuTitle(forUndoActionName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "undoMenuTitle(forUndoActionName:)")
    )]
    pub fn undo_menu_title(&self, action_name: &str) -> String {
        let _ = action_name;
        match self.absent {}
    }

    /// `Foundation.UndoManager.redoMenuTitle(forUndoActionName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "redoMenuTitle(forUndoActionName:)")
    )]
    pub fn redo_menu_title(&self, action_name: &str) -> String {
        let _ = action_name;
        match self.absent {}
    }

    /// `Foundation.UndoManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UndoManager {
        main.never()
    }
}

/// `Foundation.UndoManager.UserInfoKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.UndoManager.UserInfoKey")
)]
pub struct UndoManagerUserInfoKey {
    pub(crate) absent: Absent,
}

impl Clone for UndoManagerUserInfoKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UndoManagerUserInfoKey {
    /// `Foundation.UndoManager.UserInfoKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: &str) -> UndoManagerUserInfoKey {
        let _ = raw_value;
        main.never()
    }

    /// `Foundation.UndoManager.UserInfoKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> UndoManagerUserInfoKey {
        let _ = raw_value;
        main.never()
    }
}

/// `Foundation.Unit`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Unit"))]
pub struct Unit {
    pub(crate) absent: Absent,
}

impl Clone for Unit {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Unit {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Unit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Unit> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Unit) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Unit {
    /// `Foundation.Unit.symbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbol"))]
    pub fn symbol(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Unit.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> Unit {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.Unit.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<Unit> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.Unit.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Unit {
        platform.never()
    }

    /// `Foundation.Unit.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.Unit.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.UnitAcceleration`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UnitAcceleration"))]
pub struct UnitAcceleration {
    pub(crate) absent: Absent,
}

impl Clone for UnitAcceleration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UnitAcceleration {
    /// The value as a `Foundation.Dimension`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_dimension(&self) -> Dimension {
        match self.absent {}
    }

    /// The value as a `Foundation.Unit`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_unit(&self) -> Unit {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.UnitAcceleration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UnitAcceleration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UnitAcceleration) -> bool {
        let _ = other;
        match self.absent {}
    }
}
