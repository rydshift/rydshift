// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UndoManager {
    /// `Foundation.UndoManager.setActionName(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setActionName(_:)"))]
    pub fn set_action_name_option_localized_string_resource(
        &self,
        action_name_resource: Option<&LocalizedStringResource>,
    ) {
        let _ = action_name_resource;
        match self.absent {}
    }

    /// `Foundation.UndoManager.beginUndoGrouping()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginUndoGrouping()"))]
    pub fn begin_undo_grouping(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.endUndoGrouping()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endUndoGrouping()"))]
    pub fn end_undo_grouping(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.groupingLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingLevel"))]
    pub fn grouping_level(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.UndoManager.disableUndoRegistration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "disableUndoRegistration()"))]
    pub fn disable_undo_registration(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.enableUndoRegistration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "enableUndoRegistration()"))]
    pub fn enable_undo_registration(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.isUndoRegistrationEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUndoRegistrationEnabled"))]
    pub fn is_undo_registration_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.UndoManager.groupsByEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupsByEvent"))]
    pub fn groups_by_event(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.UndoManager.groupsByEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupsByEvent", set))]
    pub fn set_groups_by_event(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.UndoManager.levelsOfUndo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "levelsOfUndo"))]
    pub fn levels_of_undo(&self) -> isize {
        match self.absent {}
    }
}

impl UndoManager {
    /// Sets `Foundation.UndoManager.levelsOfUndo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "levelsOfUndo", set))]
    pub fn set_levels_of_undo(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.UndoManager.runLoopModes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "runLoopModes"))]
    pub fn run_loop_modes(&self) -> Vec<RunLoopMode> {
        match self.absent {}
    }

    /// Sets `Foundation.UndoManager.runLoopModes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "runLoopModes", set))]
    pub fn set_run_loop_modes(&self, value: &[&RunLoopMode]) {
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
}

impl UndoManager {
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

    /// `Foundation.UndoManager.removeAllActions()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllActions()"))]
    pub fn remove_all_actions(&self) {
        match self.absent {}
    }

    /// `Foundation.UndoManager.removeAllActions(withTarget:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeAllActions(withTarget:)")
    )]
    pub fn remove_all_actions_with_target(&self, target: &NsObject) {
        let _ = target;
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
}
