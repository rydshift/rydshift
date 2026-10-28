// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTableView.AnimationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTableView.AnimationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTableViewAnimationOptions(pub usize);

impl std::ops::BitOr for NsTableViewAnimationOptions {
    type Output = NsTableViewAnimationOptions;

    fn bitor(self, other: NsTableViewAnimationOptions) -> NsTableViewAnimationOptions {
        NsTableViewAnimationOptions(self.0 | other.0)
    }
}

impl NsTableViewAnimationOptions {
    /// `AppKit.NSTableView.AnimationOptions.effectFade`.
    pub const EFFECT_FADE: NsTableViewAnimationOptions = NsTableViewAnimationOptions(1);

    /// `AppKit.NSTableView.AnimationOptions.effectGap`.
    pub const EFFECT_GAP: NsTableViewAnimationOptions = NsTableViewAnimationOptions(2);

    /// `AppKit.NSTableView.AnimationOptions.slideUp`.
    pub const SLIDE_UP: NsTableViewAnimationOptions = NsTableViewAnimationOptions(16);

    /// `AppKit.NSTableView.AnimationOptions.slideDown`.
    pub const SLIDE_DOWN: NsTableViewAnimationOptions = NsTableViewAnimationOptions(32);

    /// `AppKit.NSTableView.AnimationOptions.slideLeft`.
    pub const SLIDE_LEFT: NsTableViewAnimationOptions = NsTableViewAnimationOptions(48);

    /// `AppKit.NSTableView.AnimationOptions.slideRight`.
    pub const SLIDE_RIGHT: NsTableViewAnimationOptions = NsTableViewAnimationOptions(64);
}

/// `AppKit.NSTableView.ColumnAutoresizingStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTableView.ColumnAutoresizingStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTableViewColumnAutoresizingStyle(pub usize);

impl NsTableViewColumnAutoresizingStyle {
    /// `AppKit.NSTableView.ColumnAutoresizingStyle.noColumnAutoresizing`.
    pub const NO_COLUMN_AUTORESIZING: NsTableViewColumnAutoresizingStyle =
        NsTableViewColumnAutoresizingStyle(0);

    /// `AppKit.NSTableView.ColumnAutoresizingStyle.uniformColumnAutoresizingStyle`.
    pub const UNIFORM_COLUMN_AUTORESIZING_STYLE: NsTableViewColumnAutoresizingStyle =
        NsTableViewColumnAutoresizingStyle(1);

    /// `AppKit.NSTableView.ColumnAutoresizingStyle.sequentialColumnAutoresizingStyle`.
    pub const SEQUENTIAL_COLUMN_AUTORESIZING_STYLE: NsTableViewColumnAutoresizingStyle =
        NsTableViewColumnAutoresizingStyle(2);

    /// `AppKit.NSTableView.ColumnAutoresizingStyle.reverseSequentialColumnAutoresizingStyle`.
    pub const REVERSE_SEQUENTIAL_COLUMN_AUTORESIZING_STYLE: NsTableViewColumnAutoresizingStyle =
        NsTableViewColumnAutoresizingStyle(3);

    /// `AppKit.NSTableView.ColumnAutoresizingStyle.lastColumnOnlyAutoresizingStyle`.
    pub const LAST_COLUMN_ONLY_AUTORESIZING_STYLE: NsTableViewColumnAutoresizingStyle =
        NsTableViewColumnAutoresizingStyle(4);

    /// `AppKit.NSTableView.ColumnAutoresizingStyle.firstColumnOnlyAutoresizingStyle`.
    pub const FIRST_COLUMN_ONLY_AUTORESIZING_STYLE: NsTableViewColumnAutoresizingStyle =
        NsTableViewColumnAutoresizingStyle(5);
}

/// `any AppKit.NSTableViewDataSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTableViewDataSource")
)]
pub struct AnyNsTableViewDataSource {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTableViewDataSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTableViewDataSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTableViewDataSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTableViewDataSource {
    /// An object that conforms to `AppKit.NSTableViewDataSource` by `value`'s impl of `NsTableViewDataSource`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTableViewDataSource>(main: MainThread, value: T) -> AnyNsTableViewDataSource {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTableViewDataSource`, which a type conforms to through an adapter: `AnyNsTableViewDataSource::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSTableViewDataSource")
)]
pub trait NsTableViewDataSource: Sized + 'static {
    optional_requirement!("numberOfRows(in:)" fn number_of_rows(&self, main: MainThread, table_view: NsTableView) -> isize);
    optional_requirement!("tableView(_:acceptDrop:row:dropOperation:)" fn table_view_accept_drop_row_drop_operation(&self, main: MainThread, table_view: NsTableView, info: AnyNsDraggingInfo, row: isize, drop_operation: NsTableViewDropOperation) -> bool);
    optional_requirement!("tableView(_:draggingSession:endedAt:operation:)" fn table_view_dragging_session_ended_at_operation(&self, main: MainThread, table_view: NsTableView, session: NsDraggingSession, screen_point: CgPoint, operation: NsDragOperation));
    optional_requirement!("tableView(_:draggingSession:willBeginAt:forRowIndexes:)" fn table_view_dragging_session_will_begin_at_for_row_indexes(&self, main: MainThread, table_view: NsTableView, session: NsDraggingSession, screen_point: CgPoint, row_indexes: IndexSet));
    optional_requirement!("tableView(_:pasteboardWriterForRow:)" fn table_view_pasteboard_writer_for_row(&self, main: MainThread, table_view: NsTableView, row: isize) -> Option<AnyNsPasteboardWriting>);
    optional_requirement!("tableView(_:sortDescriptorsDidChange:)" fn table_view_sort_descriptors_did_change(&self, main: MainThread, table_view: NsTableView, old_descriptors: Vec<NsSortDescriptor>));
    optional_requirement!("tableView(_:updateDraggingItemsForDrag:)" fn table_view_update_dragging_items_for_drag(&self, main: MainThread, table_view: NsTableView, dragging_info: AnyNsDraggingInfo));
    optional_requirement!("tableView(_:validateDrop:proposedRow:proposedDropOperation:)" fn table_view_validate_drop_proposed_row_proposed_drop_operation(&self, main: MainThread, table_view: NsTableView, info: AnyNsDraggingInfo, row: isize, drop_operation: NsTableViewDropOperation) -> NsDragOperation);
}

/// `any AppKit.NSTableViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTableViewDelegate")
)]
pub struct AnyNsTableViewDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTableViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTableViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTableViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTableViewDelegate {
    /// An object that conforms to `AppKit.NSTableViewDelegate` by `value`'s impl of `NsTableViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTableViewDelegate>(main: MainThread, value: T) -> AnyNsTableViewDelegate {
        let _ = value;
        main.never()
    }
}
