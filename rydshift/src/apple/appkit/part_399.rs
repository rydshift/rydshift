// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSplitView {
    /// `AppKit.NSSplitView.isSubviewCollapsed(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isSubviewCollapsed(_:)"))]
    pub fn is_subview_collapsed(&self, subview: &NsView) -> bool {
        let _ = subview;
        match self.absent {}
    }

    /// `AppKit.NSSplitView.minPossiblePositionOfDivider(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "minPossiblePositionOfDivider(at:)")
    )]
    pub fn min_possible_position_of_divider(&self, divider_index: isize) -> f64 {
        let _ = divider_index;
        match self.absent {}
    }

    /// `AppKit.NSSplitView.maxPossiblePositionOfDivider(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "maxPossiblePositionOfDivider(at:)")
    )]
    pub fn max_possible_position_of_divider(&self, divider_index: isize) -> f64 {
        let _ = divider_index;
        match self.absent {}
    }

    /// `AppKit.NSSplitView.setPosition(_:ofDividerAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setPosition(_:ofDividerAt:)"))]
    pub fn set_position(&self, position: f64, divider_index: isize) {
        let _ = (position, divider_index);
        match self.absent {}
    }

    /// `AppKit.NSSplitView.holdingPriorityForSubview(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "holdingPriorityForSubview(at:)")
    )]
    pub fn holding_priority_for_subview(&self, subview_index: isize) -> NsLayoutConstraintPriority {
        let _ = subview_index;
        match self.absent {}
    }

    /// `AppKit.NSSplitView.setHoldingPriority(_:forSubviewAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setHoldingPriority(_:forSubviewAt:)")
    )]
    pub fn set_holding_priority(
        &self,
        priority: &NsLayoutConstraintPriority,
        subview_index: isize,
    ) {
        let _ = (priority, subview_index);
        match self.absent {}
    }

    /// `AppKit.NSSplitView.arrangesAllSubviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrangesAllSubviews"))]
    pub fn arranges_all_subviews(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitView.arrangesAllSubviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrangesAllSubviews", set))]
    pub fn set_arranges_all_subviews(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitView.arrangedSubviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrangedSubviews"))]
    pub fn arranged_subviews(&self) -> Vec<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSSplitView.addArrangedSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addArrangedSubview(_:)"))]
    pub fn add_arranged_subview(&self, view: &NsView) {
        let _ = view;
        match self.absent {}
    }
}

impl NsSplitView {
    /// `AppKit.NSSplitView.insertArrangedSubview(_:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertArrangedSubview(_:at:)")
    )]
    pub fn insert_arranged_subview(&self, view: &NsView, index: isize) {
        let _ = (view, index);
        match self.absent {}
    }

    /// `AppKit.NSSplitView.removeArrangedSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeArrangedSubview(_:)"))]
    pub fn remove_arranged_subview(&self, view: &NsView) {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSSplitView.willResizeSubviewsNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willResizeSubviewsNotification")
    )]
    pub fn will_resize_subviews_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSSplitView.didResizeSubviewsNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didResizeSubviewsNotification")
    )]
    pub fn did_resize_subviews_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSSplitView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsSplitView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSSplitView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsSplitView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSSplitView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSplitView {
        main.never()
    }
}

/// `AppKit.NSSplitViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSplitViewController", main_actor)
)]
pub struct NsSplitViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSplitViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSplitViewController {
    /// The value as a `AppKit.NSViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view_controller(&self) -> NsViewController {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSplitViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSplitViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSplitViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
