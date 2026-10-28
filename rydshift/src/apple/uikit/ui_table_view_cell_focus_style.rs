// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITableViewCell.FocusStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableViewCell.FocusStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewCellFocusStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "custom"))]
    Custom,
}

/// `UIKit.UITableViewCell.SelectionStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableViewCell.SelectionStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewCellSelectionStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "blue"))]
    Blue,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "gray"))]
    Gray,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
}

/// `UIKit.UITableViewCell.SeparatorStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableViewCell.SeparatorStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewCellSeparatorStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "singleLine"))]
    SingleLine,
}

/// `UIKit.UITableViewCell.StateMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITableViewCell.StateMask")
)]
pub struct UiTableViewCellStateMask {
    pub(crate) absent: Absent,
}

impl Clone for UiTableViewCellStateMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTableViewCellStateMask {
    /// `UIKit.UITableViewCell.StateMask.showingEditControl`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showingEditControl", main_actor)
    )]
    pub fn showing_edit_control(main: MainThread) -> UiTableViewCellStateMask {
        main.never()
    }

    /// `UIKit.UITableViewCell.StateMask.showingDeleteConfirmation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showingDeleteConfirmation", main_actor)
    )]
    pub fn showing_delete_confirmation(main: MainThread) -> UiTableViewCellStateMask {
        main.never()
    }
}

/// `UIKit.UITableViewContentHuggingElements`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITableViewContentHuggingElements")
)]
pub struct UiTableViewContentHuggingElements {
    pub(crate) absent: Absent,
}

impl Clone for UiTableViewContentHuggingElements {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTableViewContentHuggingElements {
    /// `UIKit.UITableViewContentHuggingElements.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: isize,
    ) -> UiTableViewContentHuggingElements {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UITableViewContentHuggingElements.sectionHeaders`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sectionHeaders"))]
    pub fn section_headers(platform: Platform) -> UiTableViewContentHuggingElements {
        platform.never()
    }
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
