// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewHeaderFooterView {
    /// Sets `UIKit.UITableViewHeaderFooterView.automaticallyUpdatesContentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesContentConfiguration", set)
    )]
    pub fn set_automatically_updates_content_configuration(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView"))]
    pub fn content_view(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.automaticallyUpdatesBackgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesBackgroundConfiguration")
    )]
    pub fn automatically_updates_background_configuration(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewHeaderFooterView.automaticallyUpdatesBackgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesBackgroundConfiguration", set)
    )]
    pub fn set_automatically_updates_background_configuration(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView"))]
    pub fn background_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewHeaderFooterView.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView", set))]
    pub fn set_background_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.reuseIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reuseIdentifier"))]
    pub fn reuse_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.prepareForReuse()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareForReuse()"))]
    pub fn prepare_for_reuse(&self) {
        match self.absent {}
    }

    /// `UIKit.UITableViewHeaderFooterView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiTableViewHeaderFooterView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UITableViewHeaderFooterView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTableViewHeaderFooterView {
        main.never()
    }
}

/// `UIKit.UITableViewPlaceholder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITableViewPlaceholder", main_actor)
)]
pub struct UiTableViewPlaceholder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTableViewPlaceholder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTableViewPlaceholder {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITableViewPlaceholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTableViewPlaceholder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTableViewPlaceholder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTableViewPlaceholder {
    /// `UIKit.UITableViewPlaceholder.init(insertionIndexPath:reuseIdentifier:rowHeight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(insertionIndexPath:reuseIdentifier:rowHeight:)")
    )]
    pub fn with_insertion_index_path_reuse_identifier_row_height(
        main: MainThread,
        insertion_index_path: &IndexPath,
        reuse_identifier: &str,
        row_height: f64,
    ) -> UiTableViewPlaceholder {
        let _ = (insertion_index_path, reuse_identifier, row_height);
        main.never()
    }
}

/// `UIKit.UITableView.RowAnimation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableView.RowAnimation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewRowAnimation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fade"))]
    Fade,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "middle"))]
    Middle,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
}

/// `UIKit.UITableView.ScrollPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableView.ScrollPosition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewScrollPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "middle"))]
    Middle,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
}

/// `UIKit.UITableView.SelfSizingInvalidation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableView.SelfSizingInvalidation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewSelfSizingInvalidation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "disabled"))]
    Disabled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "enabled"))]
    Enabled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "enabledIncludingConstraints"))]
    EnabledIncludingConstraints,
}

/// `UIKit.UITableView.SeparatorInsetReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableView.SeparatorInsetReference")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewSeparatorInsetReference {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fromCellEdges"))]
    FromCellEdges,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fromAutomaticInsets"))]
    FromAutomaticInsets,
}

/// `UIKit.UITableView.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UITableView.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "plain"))]
    Plain,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "grouped"))]
    Grouped,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "insetGrouped"))]
    InsetGrouped,
}
