// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSBrowserDelegate`, which a type conforms to through an adapter: `AnyNsBrowserDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSBrowserDelegate"))]
pub trait NsBrowserDelegate: Sized + 'static {
    /// `AppKit.NSBrowserDelegate.browser(_:acceptDrop:atRow:column:dropOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:acceptDrop:atRow:column:dropOperation:)")
    )]
    fn browser_accept_drop_at_row_column_drop_operation(
        &self,
        main: MainThread,
        browser: NsBrowser,
        info: AnyNsDraggingInfo,
        row: isize,
        column: isize,
        drop_operation: NsBrowserDropOperation,
    ) -> bool {
        let _ = (browser, info, row, column, drop_operation);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:canDragRowsWith:inColumn:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:canDragRowsWith:inColumn:with:)")
    )]
    fn browser_can_drag_rows_with_in_column_with(
        &self,
        main: MainThread,
        browser: NsBrowser,
        row_indexes: IndexSet,
        column: isize,
        event: NsEvent,
    ) -> bool {
        let _ = (browser, row_indexes, column, event);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browserColumnConfigurationDidChange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browserColumnConfigurationDidChange(_:)")
    )]
    fn browser_column_configuration_did_change(
        &self,
        main: MainThread,
        notification: Notification,
    ) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:createRowsForColumn:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:createRowsForColumn:in:)")
    )]
    fn browser_create_rows_for_column_in(
        &self,
        main: MainThread,
        sender: NsBrowser,
        column: isize,
        matrix: NsMatrix,
    ) {
        let _ = (sender, column, matrix);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:didChangeLastColumn:toColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:didChangeLastColumn:toColumn:)")
    )]
    fn browser_did_change_last_column_to_column(
        &self,
        main: MainThread,
        browser: NsBrowser,
        old_last_column: isize,
        column: isize,
    ) {
        let _ = (browser, old_last_column, column);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browserDidScroll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "browserDidScroll(_:)"))]
    fn browser_did_scroll(&self, main: MainThread, sender: NsBrowser) {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:isColumnValid:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:isColumnValid:)")
    )]
    fn browser_is_column_valid(&self, main: MainThread, sender: NsBrowser, column: isize) -> bool {
        let _ = (sender, column);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:nextTypeSelectMatchFromRow:toRow:inColumn:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "browser(_:nextTypeSelectMatchFromRow:toRow:inColumn:for:)"
        )
    )]
    fn browser_next_type_select_match_from_row_to_row_in_column_for(
        &self,
        main: MainThread,
        browser: NsBrowser,
        start_row: isize,
        end_row: isize,
        column: isize,
        search_string: Option<String>,
    ) -> isize {
        let _ = (browser, start_row, end_row, column, search_string);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:numberOfRowsInColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:numberOfRowsInColumn:)")
    )]
    fn browser_number_of_rows_in_column(
        &self,
        main: MainThread,
        sender: NsBrowser,
        column: isize,
    ) -> isize {
        let _ = (sender, column);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:selectCellWith:inColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:selectCellWith:inColumn:)")
    )]
    fn browser_select_cell_with_in_column(
        &self,
        main: MainThread,
        sender: NsBrowser,
        title: String,
        column: isize,
    ) -> bool {
        let _ = (sender, title, column);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:selectRow:inColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:selectRow:inColumn:)")
    )]
    fn browser_select_row_in_column(
        &self,
        main: MainThread,
        sender: NsBrowser,
        row: isize,
        column: isize,
    ) -> bool {
        let _ = (sender, row, column);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:selectionIndexesForProposedSelection:inColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "browser(_:selectionIndexesForProposedSelection:inColumn:)"
        )
    )]
    fn browser_selection_indexes_for_proposed_selection_in_column(
        &self,
        main: MainThread,
        browser: NsBrowser,
        proposed_selection_indexes: IndexSet,
        column: isize,
    ) -> IndexSet {
        let _ = (browser, proposed_selection_indexes, column);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:shouldShowCellExpansionForRow:column:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:shouldShowCellExpansionForRow:column:)")
    )]
    fn browser_should_show_cell_expansion_for_row_column(
        &self,
        main: MainThread,
        browser: NsBrowser,
        row: isize,
        column: isize,
    ) -> bool {
        let _ = (browser, row, column);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:shouldTypeSelectFor:withCurrentSearch:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:shouldTypeSelectFor:withCurrentSearch:)")
    )]
    fn browser_should_type_select_for_with_current_search(
        &self,
        main: MainThread,
        browser: NsBrowser,
        event: NsEvent,
        search_string: Option<String>,
    ) -> bool {
        let _ = (browser, event, search_string);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:titleOfColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:titleOfColumn:)")
    )]
    fn browser_title_of_column(
        &self,
        main: MainThread,
        sender: NsBrowser,
        column: isize,
    ) -> Option<String> {
        let _ = (sender, column);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:typeSelectStringForRow:inColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:typeSelectStringForRow:inColumn:)")
    )]
    fn browser_type_select_string_for_row_in_column(
        &self,
        main: MainThread,
        browser: NsBrowser,
        row: isize,
        column: isize,
    ) -> Option<String> {
        let _ = (browser, row, column);
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browserWillScroll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "browserWillScroll(_:)"))]
    fn browser_will_scroll(&self, main: MainThread, sender: NsBrowser) {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSBrowserDelegate.browser(_:writeRowsWith:inColumn:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "browser(_:writeRowsWith:inColumn:to:)")
    )]
    fn browser_write_rows_with_in_column_to(
        &self,
        main: MainThread,
        browser: NsBrowser,
        row_indexes: IndexSet,
        column: isize,
        pasteboard: NsPasteboard,
    ) -> bool {
        let _ = (browser, row_indexes, column, pasteboard);
        main.never()
    }
}
