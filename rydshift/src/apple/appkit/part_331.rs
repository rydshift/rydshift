// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsProgressIndicator {
    /// `AppKit.NSProgressIndicator.isDisplayedWhenStopped`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDisplayedWhenStopped"))]
    pub fn is_displayed_when_stopped(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSProgressIndicator.isDisplayedWhenStopped`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isDisplayedWhenStopped", set)
    )]
    pub fn set_is_displayed_when_stopped(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsProgressIndicator {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSProgressIndicator.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsProgressIndicator> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSProgressIndicator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsProgressIndicator {
        main.never()
    }

    /// `AppKit.NSProgressIndicator.accessibilityValue()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityValue()"))]
    pub fn accessibility_value(&self) -> Option<NsNumber> {
        match self.absent {}
    }
}

/// `AppKit.NSProgressIndicator.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSProgressIndicator.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsProgressIndicatorStyle(pub usize);

impl NsProgressIndicatorStyle {
    /// `AppKit.NSProgressIndicator.Style.bar`.
    pub const BAR: NsProgressIndicatorStyle = NsProgressIndicatorStyle(0);

    /// `AppKit.NSProgressIndicator.Style.spinning`.
    pub const SPINNING: NsProgressIndicatorStyle = NsProgressIndicatorStyle(1);
}

/// `AppKit.NSRectAlignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSRectAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRectAlignment(pub isize);

impl NsRectAlignment {
    /// `AppKit.NSRectAlignment.none`.
    pub const NONE: NsRectAlignment = NsRectAlignment(0);

    /// `AppKit.NSRectAlignment.top`.
    pub const TOP: NsRectAlignment = NsRectAlignment(1);

    /// `AppKit.NSRectAlignment.topLeading`.
    pub const TOP_LEADING: NsRectAlignment = NsRectAlignment(2);

    /// `AppKit.NSRectAlignment.leading`.
    pub const LEADING: NsRectAlignment = NsRectAlignment(3);

    /// `AppKit.NSRectAlignment.bottomLeading`.
    pub const BOTTOM_LEADING: NsRectAlignment = NsRectAlignment(4);

    /// `AppKit.NSRectAlignment.bottom`.
    pub const BOTTOM: NsRectAlignment = NsRectAlignment(5);

    /// `AppKit.NSRectAlignment.bottomTrailing`.
    pub const BOTTOM_TRAILING: NsRectAlignment = NsRectAlignment(6);

    /// `AppKit.NSRectAlignment.trailing`.
    pub const TRAILING: NsRectAlignment = NsRectAlignment(7);

    /// `AppKit.NSRectAlignment.topTrailing`.
    pub const TOP_TRAILING: NsRectAlignment = NsRectAlignment(8);
}

/// `AppKit.NSResponder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSResponder", main_actor)
)]
pub struct NsResponder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsResponder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsResponder {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsResponder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsResponder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsResponder {
    /// `AppKit.NSResponder.touchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "touchBar"))]
    pub fn touch_bar(&self) -> Option<NsTouchBar> {
        match self.absent {}
    }

    /// Sets `AppKit.NSResponder.touchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "touchBar", set))]
    pub fn set_touch_bar(&self, value: Option<&NsTouchBar>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSResponder.makeTouchBar()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeTouchBar()"))]
    pub fn make_touch_bar(&self) -> Option<NsTouchBar> {
        match self.absent {}
    }

    /// `AppKit.NSResponder.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity"))]
    pub fn user_activity(&self) -> Option<NsUserActivity> {
        match self.absent {}
    }

    /// Sets `AppKit.NSResponder.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity", set))]
    pub fn set_user_activity(&self, value: Option<&NsUserActivity>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSResponder.updateUserActivityState(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateUserActivityState(_:)"))]
    pub fn update_user_activity_state(&self, user_activity: &NsUserActivity) {
        let _ = user_activity;
        match self.absent {}
    }

    /// `AppKit.NSResponder.encodeRestorableState(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encodeRestorableState(with:)")
    )]
    pub fn encode_restorable_state_with(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSResponder.encodeRestorableState(with:backgroundQueue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encodeRestorableState(with:backgroundQueue:)")
    )]
    pub fn encode_restorable_state_with_background_queue(
        &self,
        coder: &NsCoder,
        queue: &OperationQueue,
    ) {
        let _ = (coder, queue);
        match self.absent {}
    }

    /// `AppKit.NSResponder.restoreState(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "restoreState(with:)"))]
    pub fn restore_state(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSResponder.invalidateRestorableState()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateRestorableState()"))]
    pub fn invalidate_restorable_state(&self) {
        match self.absent {}
    }
}
