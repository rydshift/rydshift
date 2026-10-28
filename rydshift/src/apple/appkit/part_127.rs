// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDraggingItemImageComponentKey {
    /// `AppKit.NSDraggingItem.ImageComponentKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsDraggingItemImageComponentKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSDraggingItem.ImageComponentKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsDraggingItemImageComponentKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSDraggingItem.ImageComponentKey.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "icon"))]
    pub fn icon(platform: Platform) -> NsDraggingItemImageComponentKey {
        platform.never()
    }

    /// `AppKit.NSDraggingItem.ImageComponentKey.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "label"))]
    pub fn label(platform: Platform) -> NsDraggingItemImageComponentKey {
        platform.never()
    }
}

/// `AppKit.NSDraggingSession`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSDraggingSession"))]
pub struct NsDraggingSession {
    pub(crate) absent: Absent,
}

impl Clone for NsDraggingSession {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDraggingSession {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDraggingSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDraggingSession> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDraggingSession) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDraggingSession {
    /// `AppKit.NSDraggingSession.draggingFormation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingFormation"))]
    pub fn dragging_formation(&self) -> NsDraggingFormation {
        match self.absent {}
    }

    /// Sets `AppKit.NSDraggingSession.draggingFormation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingFormation", set))]
    pub fn set_dragging_formation(&self, value: NsDraggingFormation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDraggingSession.animatesToStartingPositionsOnCancelOrFail`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "animatesToStartingPositionsOnCancelOrFail")
    )]
    pub fn animates_to_starting_positions_on_cancel_or_fail(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDraggingSession.animatesToStartingPositionsOnCancelOrFail`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "animatesToStartingPositionsOnCancelOrFail", set)
    )]
    pub fn set_animates_to_starting_positions_on_cancel_or_fail(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDraggingSession.draggingLeaderIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingLeaderIndex"))]
    pub fn dragging_leader_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSDraggingSession.draggingLeaderIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingLeaderIndex", set))]
    pub fn set_dragging_leader_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDraggingSession.draggingPasteboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingPasteboard"))]
    pub fn dragging_pasteboard(&self) -> NsPasteboard {
        match self.absent {}
    }

    /// `AppKit.NSDraggingSession.draggingSequenceNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingSequenceNumber"))]
    pub fn dragging_sequence_number(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSDraggingSession.draggingLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingLocation"))]
    pub fn dragging_location(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSDraggingSession.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDraggingSession {
        platform.never()
    }
}

/// `AppKit.NSEvent`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSEvent"))]
pub struct NsEvent {
    pub(crate) absent: Absent,
}

impl Clone for NsEvent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsEvent {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsEvent> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsEvent) -> bool {
        let _ = other;
        match self.absent {}
    }
}
