// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITableViewContentHuggingElements`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewContentHuggingElements", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewContentHuggingElements(pub isize);

impl std::ops::BitOr for UiTableViewContentHuggingElements {
    type Output = UiTableViewContentHuggingElements;

    fn bitor(self, other: UiTableViewContentHuggingElements) -> UiTableViewContentHuggingElements {
        UiTableViewContentHuggingElements(self.0 | other.0)
    }
}

impl UiTableViewContentHuggingElements {
    /// `UIKit.UITableViewContentHuggingElements.sectionHeaders`.
    pub const SECTION_HEADERS: UiTableViewContentHuggingElements =
        UiTableViewContentHuggingElements(1);
}

/// `UIKit.UITableViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITableViewController", main_actor)
)]
pub struct UiTableViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTableViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTableViewController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITableViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTableViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTableViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
