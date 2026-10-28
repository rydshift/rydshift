// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsRuleEditor {
    /// Sets `AppKit.NSRuleEditor.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.canRemoveAllRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canRemoveAllRows"))]
    pub fn can_remove_all_rows(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSRuleEditor.canRemoveAllRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canRemoveAllRows", set))]
    pub fn set_can_remove_all_rows(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.predicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "predicate"))]
    pub fn predicate(&self) -> Option<NsPredicate> {
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.reloadPredicate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadPredicate()"))]
    pub fn reload_predicate(&self) {
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.predicate(forRow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "predicate(forRow:)"))]
    pub fn predicate_for_row(&self, row: isize) -> Option<NsPredicate> {
        let _ = row;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.numberOfRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfRows"))]
    pub fn number_of_rows(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.subrowIndexes(forRow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subrowIndexes(forRow:)"))]
    pub fn subrow_indexes(&self, row_index: isize) -> IndexSet {
        let _ = row_index;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.row(forDisplayValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "row(forDisplayValue:)"))]
    pub fn row(&self, display_value: &NsObject) -> isize {
        let _ = display_value;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.rowType(forRow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rowType(forRow:)"))]
    pub fn row_type(&self, row_index: isize) -> NsRuleEditorRowType {
        let _ = row_index;
        match self.absent {}
    }
}

impl NsRuleEditor {
    /// `AppKit.NSRuleEditor.parentRow(forRow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "parentRow(forRow:)"))]
    pub fn parent_row(&self, row_index: isize) -> isize {
        let _ = row_index;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.addRow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addRow(_:)"))]
    pub fn add_row(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.insertRow(at:with:asSubrowOfRow:animate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertRow(at:with:asSubrowOfRow:animate:)")
    )]
    pub fn insert_row(
        &self,
        row_index: isize,
        row_type: NsRuleEditorRowType,
        parent_row: isize,
        should_animate: bool,
    ) {
        let _ = (row_index, row_type, parent_row, should_animate);
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.setCriteria(_:andDisplayValues:forRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setCriteria(_:andDisplayValues:forRowAt:)")
    )]
    pub fn set_criteria(&self, criteria: &[&NsObject], values: &[&NsObject], row_index: isize) {
        let _ = (criteria, values, row_index);
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.removeRow(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeRow(at:)"))]
    pub fn remove_row(&self, row_index: isize) {
        let _ = row_index;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.removeRows(at:includeSubrows:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeRows(at:includeSubrows:)")
    )]
    pub fn remove_rows(&self, row_indexes: &IndexSet, include_subrows: bool) {
        let _ = (row_indexes, include_subrows);
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.selectedRowIndexes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedRowIndexes"))]
    pub fn selected_row_indexes(&self) -> IndexSet {
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.selectRowIndexes(_:byExtendingSelection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectRowIndexes(_:byExtendingSelection:)")
    )]
    pub fn select_row_indexes(&self, indexes: &IndexSet, extend: bool) {
        let _ = (indexes, extend);
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.rowTypeKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowTypeKeyPath"))]
    pub fn row_type_key_path(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSRuleEditor.rowTypeKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowTypeKeyPath", set))]
    pub fn set_row_type_key_path(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl NsRuleEditor {
    /// `AppKit.NSRuleEditor.subrowsKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subrowsKeyPath"))]
    pub fn subrows_key_path(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSRuleEditor.subrowsKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subrowsKeyPath", set))]
    pub fn set_subrows_key_path(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.criteriaKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "criteriaKeyPath"))]
    pub fn criteria_key_path(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSRuleEditor.criteriaKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "criteriaKeyPath", set))]
    pub fn set_criteria_key_path(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.displayValuesKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayValuesKeyPath"))]
    pub fn display_values_key_path(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSRuleEditor.displayValuesKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayValuesKeyPath", set))]
    pub fn set_display_values_key_path(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.rowsDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "rowsDidChangeNotification")
    )]
    pub fn rows_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSRuleEditor.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsRuleEditor {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSRuleEditor.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsRuleEditor> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSRuleEditor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsRuleEditor {
        main.never()
    }
}
