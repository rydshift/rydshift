// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplicationRemoteNotificationType {
    /// `AppKit.NSApplication.RemoteNotificationType.badge`.
    pub const BADGE: NsApplicationRemoteNotificationType = NsApplicationRemoteNotificationType(1);

    /// `AppKit.NSApplication.RemoteNotificationType.sound`.
    pub const SOUND: NsApplicationRemoteNotificationType = NsApplicationRemoteNotificationType(2);

    /// `AppKit.NSApplication.RemoteNotificationType.alert`.
    pub const ALERT: NsApplicationRemoteNotificationType = NsApplicationRemoteNotificationType(4);
}

/// `AppKit.NSApplication.RequestUserAttentionType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSApplication.RequestUserAttentionType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsApplicationRequestUserAttentionType(pub usize);

impl NsApplicationRequestUserAttentionType {
    /// `AppKit.NSApplication.RequestUserAttentionType.criticalRequest`.
    pub const CRITICAL_REQUEST: NsApplicationRequestUserAttentionType =
        NsApplicationRequestUserAttentionType(0);

    /// `AppKit.NSApplication.RequestUserAttentionType.informationalRequest`.
    pub const INFORMATIONAL_REQUEST: NsApplicationRequestUserAttentionType =
        NsApplicationRequestUserAttentionType(10);
}

/// `AppKit.NSApplication.TerminateReply`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSApplication.TerminateReply")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsApplicationTerminateReply(pub usize);

impl NsApplicationTerminateReply {
    /// `AppKit.NSApplication.TerminateReply.terminateCancel`.
    pub const TERMINATE_CANCEL: NsApplicationTerminateReply = NsApplicationTerminateReply(0);

    /// `AppKit.NSApplication.TerminateReply.terminateNow`.
    pub const TERMINATE_NOW: NsApplicationTerminateReply = NsApplicationTerminateReply(1);

    /// `AppKit.NSApplication.TerminateReply.terminateLater`.
    pub const TERMINATE_LATER: NsApplicationTerminateReply = NsApplicationTerminateReply(2);
}

/// `AppKit.NSApplication.WindowListOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSApplication.WindowListOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsApplicationWindowListOptions(pub isize);

impl std::ops::BitOr for NsApplicationWindowListOptions {
    type Output = NsApplicationWindowListOptions;

    fn bitor(self, other: NsApplicationWindowListOptions) -> NsApplicationWindowListOptions {
        NsApplicationWindowListOptions(self.0 | other.0)
    }
}

impl NsApplicationWindowListOptions {
    /// `AppKit.NSApplication.WindowListOptions.orderedFrontToBack`.
    pub const ORDERED_FRONT_TO_BACK: NsApplicationWindowListOptions =
        NsApplicationWindowListOptions(1);
}

/// `AppKit.NSArrayController`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSArrayController"))]
pub struct NsArrayController {
    pub(crate) absent: Absent,
}

impl Clone for NsArrayController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsArrayController {
    /// The value as a `AppKit.NSObjectController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object_controller(&self) -> NsObjectController {
        match self.absent {}
    }

    /// The value as a `AppKit.NSController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_controller(&self) -> NsController {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSArrayController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsArrayController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsArrayController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsArrayController {
    /// `AppKit.NSArrayController.rearrangeObjects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rearrangeObjects()"))]
    pub fn rearrange_objects(&self) {
        match self.absent {}
    }

    /// `AppKit.NSArrayController.automaticallyRearrangesObjects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyRearrangesObjects")
    )]
    pub fn automatically_rearranges_objects(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSArrayController.automaticallyRearrangesObjects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyRearrangesObjects", set)
    )]
    pub fn set_automatically_rearranges_objects(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.automaticRearrangementKeyPaths`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticRearrangementKeyPaths")
    )]
    pub fn automatic_rearrangement_key_paths(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `AppKit.NSArrayController.didChangeArrangementCriteria()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "didChangeArrangementCriteria()")
    )]
    pub fn did_change_arrangement_criteria(&self) {
        match self.absent {}
    }

    /// `AppKit.NSArrayController.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptors"))]
    pub fn sort_descriptors(&self) -> Vec<NsSortDescriptor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSArrayController.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptors", set))]
    pub fn set_sort_descriptors(&self, value: &[&NsSortDescriptor]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.filterPredicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filterPredicate"))]
    pub fn filter_predicate(&self) -> Option<NsPredicate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSArrayController.filterPredicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filterPredicate", set))]
    pub fn set_filter_predicate(&self, value: Option<&NsPredicate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.clearsFilterPredicateOnInsertion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsFilterPredicateOnInsertion")
    )]
    pub fn clears_filter_predicate_on_insertion(&self) -> bool {
        match self.absent {}
    }
}
