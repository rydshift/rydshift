// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewController {
    /// `UIKit.UITableViewController.indexPathForPreferredFocusedView(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexPathForPreferredFocusedView(in:)")
    )]
    pub fn index_path_for_preferred_focused_view(
        &self,
        table_view: &UiTableView,
    ) -> Option<IndexPath> {
        let _ = table_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:selectionFollowsFocusForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:selectionFollowsFocusForRowAt:)")
    )]
    pub fn table_view_selection_follows_focus_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:shouldSpringLoadRowAt:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:shouldSpringLoadRowAt:with:)")
    )]
    pub fn table_view_should_spring_load_row_at_with(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
        context: &AnyUiSpringLoadedInteractionContext,
    ) -> bool {
        let _ = (table_view, index_path, context);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:shouldBeginMultipleSelectionInteractionAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:shouldBeginMultipleSelectionInteractionAt:)")
    )]
    pub fn table_view_should_begin_multiple_selection_interaction_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:didBeginMultipleSelectionInteractionAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:didBeginMultipleSelectionInteractionAt:)")
    )]
    pub fn table_view_did_begin_multiple_selection_interaction_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableViewDidEndMultipleSelectionInteraction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableViewDidEndMultipleSelectionInteraction(_:)")
    )]
    pub fn table_view_did_end_multiple_selection_interaction(&self, table_view: &UiTableView) {
        let _ = table_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:contextMenuConfigurationForRowAt:point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:contextMenuConfigurationForRowAt:point:)")
    )]
    pub fn table_view_context_menu_configuration_for_row_at_point(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
        point: CgPoint,
    ) -> Option<UiContextMenuConfiguration> {
        let _ = (table_view, index_path, point);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:previewForHighlightingContextMenuWithConfiguration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "tableView(_:previewForHighlightingContextMenuWithConfiguration:)"
        )
    )]
    pub fn table_view_preview_for_highlighting_context_menu_with_configuration(
        &self,
        table_view: &UiTableView,
        configuration: &UiContextMenuConfiguration,
    ) -> Option<UiTargetedPreview> {
        let _ = (table_view, configuration);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:previewForDismissingContextMenuWithConfiguration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "tableView(_:previewForDismissingContextMenuWithConfiguration:)"
        )
    )]
    pub fn table_view_preview_for_dismissing_context_menu_with_configuration(
        &self,
        table_view: &UiTableView,
        configuration: &UiContextMenuConfiguration,
    ) -> Option<UiTargetedPreview> {
        let _ = (table_view, configuration);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:willPerformPreviewActionForMenuWith:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "tableView(_:willPerformPreviewActionForMenuWith:animator:)"
        )
    )]
    pub fn table_view_will_perform_preview_action_for_menu_with_animator(
        &self,
        table_view: &UiTableView,
        configuration: &UiContextMenuConfiguration,
        animator: &AnyUiContextMenuInteractionCommitAnimating,
    ) {
        let _ = (table_view, configuration, animator);
        match self.absent {}
    }
}

impl UiTableViewController {
    /// `UIKit.UITableViewController.tableView(_:willDisplayContextMenu:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:willDisplayContextMenu:animator:)")
    )]
    pub fn table_view_will_display_context_menu_animator(
        &self,
        table_view: &UiTableView,
        configuration: &UiContextMenuConfiguration,
        animator: Option<&AnyUiContextMenuInteractionAnimating>,
    ) {
        let _ = (table_view, configuration, animator);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:willEndContextMenuInteraction:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:willEndContextMenuInteraction:animator:)")
    )]
    pub fn table_view_will_end_context_menu_interaction_animator(
        &self,
        table_view: &UiTableView,
        configuration: &UiContextMenuConfiguration,
        animator: Option<&AnyUiContextMenuInteractionAnimating>,
    ) {
        let _ = (table_view, configuration, animator);
        match self.absent {}
    }
}

/// `any UIKit.UITableViewDataSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITableViewDataSource", main_actor)
)]
pub struct AnyUiTableViewDataSource {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTableViewDataSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTableViewDataSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTableViewDataSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTableViewDataSource {
    /// An object that conforms to `UIKit.UITableViewDataSource` by `value`'s impl of `UiTableViewDataSource`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTableViewDataSource>(main: MainThread, value: T) -> AnyUiTableViewDataSource {
        let _ = value;
        main.never()
    }
}
