// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITableView.RowAnimation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITableView.RowAnimation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewRowAnimation(pub isize);

impl UiTableViewRowAnimation {
    /// `UIKit.UITableView.RowAnimation.fade`.
    pub const FADE: UiTableViewRowAnimation = UiTableViewRowAnimation(0);

    /// `UIKit.UITableView.RowAnimation.right`.
    pub const RIGHT: UiTableViewRowAnimation = UiTableViewRowAnimation(1);

    /// `UIKit.UITableView.RowAnimation.left`.
    pub const LEFT: UiTableViewRowAnimation = UiTableViewRowAnimation(2);

    /// `UIKit.UITableView.RowAnimation.top`.
    pub const TOP: UiTableViewRowAnimation = UiTableViewRowAnimation(3);

    /// `UIKit.UITableView.RowAnimation.bottom`.
    pub const BOTTOM: UiTableViewRowAnimation = UiTableViewRowAnimation(4);

    /// `UIKit.UITableView.RowAnimation.none`.
    pub const NONE: UiTableViewRowAnimation = UiTableViewRowAnimation(5);

    /// `UIKit.UITableView.RowAnimation.middle`.
    pub const MIDDLE: UiTableViewRowAnimation = UiTableViewRowAnimation(6);

    /// `UIKit.UITableView.RowAnimation.automatic`.
    pub const AUTOMATIC: UiTableViewRowAnimation = UiTableViewRowAnimation(100);
}

/// `UIKit.UITableView.ScrollPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableView.ScrollPosition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewScrollPosition(pub isize);

impl UiTableViewScrollPosition {
    /// `UIKit.UITableView.ScrollPosition.none`.
    pub const NONE: UiTableViewScrollPosition = UiTableViewScrollPosition(0);

    /// `UIKit.UITableView.ScrollPosition.top`.
    pub const TOP: UiTableViewScrollPosition = UiTableViewScrollPosition(1);

    /// `UIKit.UITableView.ScrollPosition.middle`.
    pub const MIDDLE: UiTableViewScrollPosition = UiTableViewScrollPosition(2);

    /// `UIKit.UITableView.ScrollPosition.bottom`.
    pub const BOTTOM: UiTableViewScrollPosition = UiTableViewScrollPosition(3);
}

/// `UIKit.UITableView.SelfSizingInvalidation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableView.SelfSizingInvalidation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewSelfSizingInvalidation(pub isize);

impl UiTableViewSelfSizingInvalidation {
    /// `UIKit.UITableView.SelfSizingInvalidation.disabled`.
    pub const DISABLED: UiTableViewSelfSizingInvalidation = UiTableViewSelfSizingInvalidation(0);

    /// `UIKit.UITableView.SelfSizingInvalidation.enabled`.
    pub const ENABLED: UiTableViewSelfSizingInvalidation = UiTableViewSelfSizingInvalidation(1);

    /// `UIKit.UITableView.SelfSizingInvalidation.enabledIncludingConstraints`.
    pub const ENABLED_INCLUDING_CONSTRAINTS: UiTableViewSelfSizingInvalidation =
        UiTableViewSelfSizingInvalidation(2);
}

/// `UIKit.UITableView.SeparatorInsetReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableView.SeparatorInsetReference")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewSeparatorInsetReference(pub isize);

impl UiTableViewSeparatorInsetReference {
    /// `UIKit.UITableView.SeparatorInsetReference.fromCellEdges`.
    pub const FROM_CELL_EDGES: UiTableViewSeparatorInsetReference =
        UiTableViewSeparatorInsetReference(0);

    /// `UIKit.UITableView.SeparatorInsetReference.fromAutomaticInsets`.
    pub const FROM_AUTOMATIC_INSETS: UiTableViewSeparatorInsetReference =
        UiTableViewSeparatorInsetReference(1);
}

/// `UIKit.UITableView.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITableView.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewStyle(pub isize);

impl UiTableViewStyle {
    /// `UIKit.UITableView.Style.plain`.
    pub const PLAIN: UiTableViewStyle = UiTableViewStyle(0);

    /// `UIKit.UITableView.Style.grouped`.
    pub const GROUPED: UiTableViewStyle = UiTableViewStyle(1);

    /// `UIKit.UITableView.Style.insetGrouped`.
    pub const INSET_GROUPED: UiTableViewStyle = UiTableViewStyle(2);
}

/// `UIKit.UITapGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITapGestureRecognizer", main_actor)
)]
pub struct UiTapGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTapGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTapGestureRecognizer {
    /// The value as a `UIKit.UIGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_gesture_recognizer(&self) -> UiGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITapGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTapGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTapGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTapGestureRecognizer {
    /// `UIKit.UITapGestureRecognizer.numberOfTapsRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTapsRequired"))]
    pub fn number_of_taps_required(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UITapGestureRecognizer.numberOfTapsRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTapsRequired", set))]
    pub fn set_number_of_taps_required(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITapGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTouchesRequired"))]
    pub fn number_of_touches_required(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UITapGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "numberOfTouchesRequired", set)
    )]
    pub fn set_number_of_touches_required(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITapGestureRecognizer.buttonMaskRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonMaskRequired"))]
    pub fn button_mask_required(&self) -> UiEventButtonMask {
        match self.absent {}
    }

    /// Sets `UIKit.UITapGestureRecognizer.buttonMaskRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonMaskRequired", set))]
    pub fn set_button_mask_required(&self, value: UiEventButtonMask) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITapGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTapGestureRecognizer {
        main.never()
    }

    /// `UIKit.UITapGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTapGestureRecognizer> {
        let _ = coder;
        main.never()
    }
}
