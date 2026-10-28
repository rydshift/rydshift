// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewController {
    /// `UIKit.UITableViewController.init(style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:)"))]
    pub fn with_style(main: MainThread, style: UiTableViewStyle) -> UiTableViewController {
        let _ = style;
        main.never()
    }

    /// `UIKit.UITableViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiTableViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UITableViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTableViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITableViewController.tableView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableView"))]
    pub fn table_view(&self) -> Option<UiTableView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewController.tableView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableView", set))]
    pub fn set_table_view(&self, value: Option<&UiTableView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.clearsSelectionOnViewWillAppear`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsSelectionOnViewWillAppear")
    )]
    pub fn clears_selection_on_view_will_appear(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewController.clearsSelectionOnViewWillAppear`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsSelectionOnViewWillAppear", set)
    )]
    pub fn set_clears_selection_on_view_will_appear(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.refreshControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "refreshControl"))]
    pub fn refresh_control(&self) -> Option<UiRefreshControl> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewController.refreshControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "refreshControl", set))]
    pub fn set_refresh_control(&self, value: Option<&UiRefreshControl>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTableViewController {
        main.never()
    }
}

/// `UIKit.UITableViewDiffableDataSourceReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITableViewDiffableDataSourceReference", main_actor)
)]
pub struct UiTableViewDiffableDataSourceReference {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTableViewDiffableDataSourceReference {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTableViewDiffableDataSourceReference {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITableViewDiffableDataSourceReference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTableViewDiffableDataSourceReference> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTableViewDiffableDataSourceReference) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTableViewDiffableDataSourceReference {
    /// `UIKit.UITableViewDiffableDataSourceReference.snapshot()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "snapshot()"))]
    pub fn snapshot(&self) -> NsDiffableDataSourceSnapshotReference {
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.applySnapshot(_:animatingDifferences:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applySnapshot(_:animatingDifferences:)")
    )]
    pub fn apply_snapshot_animating_differences(
        &self,
        snapshot: &NsDiffableDataSourceSnapshotReference,
        animating_differences: bool,
    ) {
        let _ = (snapshot, animating_differences);
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.applySnapshot(usingReloadData:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applySnapshot(usingReloadData:)")
    )]
    pub fn apply_snapshot_using_reload_data(
        &self,
        snapshot: &NsDiffableDataSourceSnapshotReference,
    ) {
        let _ = snapshot;
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.index(forSectionIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "index(forSectionIdentifier:)")
    )]
    pub fn index_(&self, identifier: &NsObject) -> isize {
        let _ = identifier;
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.indexPath(forItemIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPath(forItemIdentifier:)")
    )]
    pub fn index_path(&self, identifier: &NsObject) -> Option<IndexPath> {
        let _ = identifier;
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.defaultRowAnimation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultRowAnimation"))]
    pub fn default_row_animation(&self) -> UiTableViewRowAnimation {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewDiffableDataSourceReference.defaultRowAnimation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultRowAnimation", set))]
    pub fn set_default_row_animation(&self, value: UiTableViewRowAnimation) {
        let _ = value;
        match self.absent {}
    }
}
