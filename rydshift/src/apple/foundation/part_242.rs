// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UndoManager {
    /// Sets `Foundation.UndoManager.levelsOfUndo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "levelsOfUndo", set))]
    pub fn set_levels_of_undo(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.UndoManager.undo()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "undo()"))]
    pub fn undo(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.redo()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "redo()"))]
    pub fn redo(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.undoNestedGroup()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "undoNestedGroup()"))]
    pub fn undo_nested_group(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.canUndo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canUndo"))]
    pub fn can_undo(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.UndoManager.canRedo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canRedo"))]
    pub fn can_redo(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.UndoManager.undoCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "undoCount"))]
    pub fn undo_count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.UndoManager.redoCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "redoCount"))]
    pub fn redo_count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.UndoManager.isUndoing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUndoing"))]
    pub fn is_undoing(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.UndoManager.isRedoing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRedoing"))]
    pub fn is_redoing(&self) -> bool {
        match self.absent {}
    }
}

impl UndoManager {
    /// `Foundation.UndoManager.removeAllActions()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllActions()"))]
    pub fn remove_all_actions(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.setActionIsDiscardable(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setActionIsDiscardable(_:)"))]
    pub fn set_action_is_discardable(&self, discardable: bool) {
        let _ = discardable;
        match self.absent {}
    }

    /// `Foundation.UndoManager.undoActionIsDiscardable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "undoActionIsDiscardable"))]
    pub fn undo_action_is_discardable(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.UndoManager.redoActionIsDiscardable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "redoActionIsDiscardable"))]
    pub fn redo_action_is_discardable(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.UndoManager.undoActionName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "undoActionName"))]
    pub fn undo_action_name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.UndoManager.redoActionName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "redoActionName"))]
    pub fn redo_action_name(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.UndoManager.setActionName(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setActionName(_:)"))]
    pub fn set_action_name_str(&self, action_name: &str) {
        let _ = action_name;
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
}

impl UndoManager {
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

/// `Foundation.Unit`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Unit"))]
pub struct Unit {
    absent: Absent,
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
}
