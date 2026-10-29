// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITableViewCell.EditingStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.EditingStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellEditingStyle(pub isize);

impl UiTableViewCellEditingStyle {
    /// `UIKit.UITableViewCell.EditingStyle.none`.
    pub const NONE: UiTableViewCellEditingStyle = UiTableViewCellEditingStyle(0);

    /// `UIKit.UITableViewCell.EditingStyle.delete`.
    pub const DELETE: UiTableViewCellEditingStyle = UiTableViewCellEditingStyle(1);

    /// `UIKit.UITableViewCell.EditingStyle.insert`.
    pub const INSERT: UiTableViewCellEditingStyle = UiTableViewCellEditingStyle(2);
}

/// `UIKit.UITableViewCell.FocusStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.FocusStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellFocusStyle(pub isize);

impl UiTableViewCellFocusStyle {
    /// `UIKit.UITableViewCell.FocusStyle.default`.
    pub const DEFAULT: UiTableViewCellFocusStyle = UiTableViewCellFocusStyle(0);

    /// `UIKit.UITableViewCell.FocusStyle.custom`.
    pub const CUSTOM: UiTableViewCellFocusStyle = UiTableViewCellFocusStyle(1);
}

/// `UIKit.UITableViewCell.SelectionStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.SelectionStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellSelectionStyle(pub isize);

impl UiTableViewCellSelectionStyle {
    /// `UIKit.UITableViewCell.SelectionStyle.none`.
    pub const NONE: UiTableViewCellSelectionStyle = UiTableViewCellSelectionStyle(0);

    /// `UIKit.UITableViewCell.SelectionStyle.blue`.
    pub const BLUE: UiTableViewCellSelectionStyle = UiTableViewCellSelectionStyle(1);

    /// `UIKit.UITableViewCell.SelectionStyle.gray`.
    pub const GRAY: UiTableViewCellSelectionStyle = UiTableViewCellSelectionStyle(2);

    /// `UIKit.UITableViewCell.SelectionStyle.default`.
    pub const DEFAULT: UiTableViewCellSelectionStyle = UiTableViewCellSelectionStyle(3);
}

/// `UIKit.UITableViewCell.SeparatorStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.SeparatorStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellSeparatorStyle(pub isize);

impl UiTableViewCellSeparatorStyle {
    /// `UIKit.UITableViewCell.SeparatorStyle.none`.
    pub const NONE: UiTableViewCellSeparatorStyle = UiTableViewCellSeparatorStyle(0);

    /// `UIKit.UITableViewCell.SeparatorStyle.singleLine`.
    pub const SINGLE_LINE: UiTableViewCellSeparatorStyle = UiTableViewCellSeparatorStyle(1);
}

/// `UIKit.UITableViewCell.StateMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.StateMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellStateMask(pub usize);

impl std::ops::BitOr for UiTableViewCellStateMask {
    type Output = UiTableViewCellStateMask;

    fn bitor(self, other: UiTableViewCellStateMask) -> UiTableViewCellStateMask {
        UiTableViewCellStateMask(self.0 | other.0)
    }
}

impl UiTableViewCellStateMask {
    /// `UIKit.UITableViewCell.StateMask.showingEditControl`.
    pub const SHOWING_EDIT_CONTROL: UiTableViewCellStateMask = UiTableViewCellStateMask(1);

    /// `UIKit.UITableViewCell.StateMask.showingDeleteConfirmation`.
    pub const SHOWING_DELETE_CONFIRMATION: UiTableViewCellStateMask = UiTableViewCellStateMask(2);
}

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
