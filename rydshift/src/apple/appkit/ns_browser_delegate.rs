// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSBrowserDelegate`, which a type conforms to through an adapter: `AnyNsBrowserDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSBrowserDelegate"))]
pub trait NsBrowserDelegate: Sized + 'static {
    optional_requirement!("browser(_:acceptDrop:atRow:column:dropOperation:)" fn browser_accept_drop_at_row_column_drop_operation(&self, main: MainThread, browser: NsBrowser, info: AnyNsDraggingInfo, row: isize, column: isize, drop_operation: NsBrowserDropOperation) -> bool);
    optional_requirement!("browser(_:canDragRowsWith:inColumn:with:)" fn browser_can_drag_rows_with_in_column_with(&self, main: MainThread, browser: NsBrowser, row_indexes: IndexSet, column: isize, event: NsEvent) -> bool);
    optional_requirement!("browserColumnConfigurationDidChange(_:)" fn browser_column_configuration_did_change(&self, main: MainThread, notification: Notification));
    optional_requirement!("browser(_:createRowsForColumn:in:)" fn browser_create_rows_for_column_in(&self, main: MainThread, sender: NsBrowser, column: isize, matrix: NsMatrix));
    optional_requirement!("browser(_:didChangeLastColumn:toColumn:)" fn browser_did_change_last_column_to_column(&self, main: MainThread, browser: NsBrowser, old_last_column: isize, column: isize));
    optional_requirement!("browserDidScroll(_:)" fn browser_did_scroll(&self, main: MainThread, sender: NsBrowser));
    optional_requirement!("browser(_:isColumnValid:)" fn browser_is_column_valid(&self, main: MainThread, sender: NsBrowser, column: isize) -> bool);
    optional_requirement!("browser(_:nextTypeSelectMatchFromRow:toRow:inColumn:for:)" fn browser_next_type_select_match_from_row_to_row_in_column_for(&self, main: MainThread, browser: NsBrowser, start_row: isize, end_row: isize, column: isize, search_string: Option<String>) -> isize);
    optional_requirement!("browser(_:numberOfRowsInColumn:)" fn browser_number_of_rows_in_column(&self, main: MainThread, sender: NsBrowser, column: isize) -> isize);
    optional_requirement!("browser(_:selectCellWith:inColumn:)" fn browser_select_cell_with_in_column(&self, main: MainThread, sender: NsBrowser, title: String, column: isize) -> bool);
    optional_requirement!("browser(_:selectRow:inColumn:)" fn browser_select_row_in_column(&self, main: MainThread, sender: NsBrowser, row: isize, column: isize) -> bool);
    optional_requirement!("browser(_:selectionIndexesForProposedSelection:inColumn:)" fn browser_selection_indexes_for_proposed_selection_in_column(&self, main: MainThread, browser: NsBrowser, proposed_selection_indexes: IndexSet, column: isize) -> IndexSet);
    optional_requirement!("browser(_:shouldShowCellExpansionForRow:column:)" fn browser_should_show_cell_expansion_for_row_column(&self, main: MainThread, browser: NsBrowser, row: isize, column: isize) -> bool);
    optional_requirement!("browser(_:shouldTypeSelectFor:withCurrentSearch:)" fn browser_should_type_select_for_with_current_search(&self, main: MainThread, browser: NsBrowser, event: NsEvent, search_string: Option<String>) -> bool);
    optional_requirement!("browser(_:titleOfColumn:)" fn browser_title_of_column(&self, main: MainThread, sender: NsBrowser, column: isize) -> Option<String>);
    optional_requirement!("browser(_:typeSelectStringForRow:inColumn:)" fn browser_type_select_string_for_row_in_column(&self, main: MainThread, browser: NsBrowser, row: isize, column: isize) -> Option<String>);
    optional_requirement!("browserWillScroll(_:)" fn browser_will_scroll(&self, main: MainThread, sender: NsBrowser));
    optional_requirement!("browser(_:writeRowsWith:inColumn:to:)" fn browser_write_rows_with_in_column_to(&self, main: MainThread, browser: NsBrowser, row_indexes: IndexSet, column: isize, pasteboard: NsPasteboard) -> bool);
}

/// `AppKit.NSBrowser.DropOperation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSBrowser.DropOperation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBrowserDropOperation(pub usize);

impl NsBrowserDropOperation {
    /// `AppKit.NSBrowser.DropOperation.on`.
    pub const ON: NsBrowserDropOperation = NsBrowserDropOperation(0);

    /// `AppKit.NSBrowser.DropOperation.above`.
    pub const ABOVE: NsBrowserDropOperation = NsBrowserDropOperation(1);
}

/// `AppKit.NSButton`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSButton", main_actor))]
pub struct NsButton {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsButton {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsButton {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsButton> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsButton) -> bool {
        let _ = other;
        match self.absent {}
    }
}
