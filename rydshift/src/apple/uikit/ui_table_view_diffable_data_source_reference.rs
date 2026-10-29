// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.UITableViewDiffableDataSourceReference.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTableViewDiffableDataSourceReference {
        main.never()
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.tableView(_:numberOfRowsInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:numberOfRowsInSection:)")
    )]
    pub fn table_view_number_of_rows_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> isize {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.tableView(_:cellForRowAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tableView(_:cellForRowAt:)"))]
    pub fn table_view_cell_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> UiTableViewCell {
        let _ = (table_view, index_path);
        match self.absent {}
    }
}
