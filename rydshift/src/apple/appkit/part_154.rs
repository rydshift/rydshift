// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCursorFrameResizeDirectionSet {
    /// `AppKit.NSCursor.FrameResizeDirection.Set.inward`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inward"))]
    pub fn inward(platform: Platform) -> NsCursorFrameResizeDirectionSet {
        platform.never()
    }

    /// `AppKit.NSCursor.FrameResizeDirection.Set.outward`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "outward"))]
    pub fn outward(platform: Platform) -> NsCursorFrameResizeDirectionSet {
        platform.never()
    }

    /// `AppKit.NSCursor.FrameResizeDirection.Set.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> NsCursorFrameResizeDirectionSet {
        platform.never()
    }

    /// `AppKit.NSCursor.FrameResizeDirection.Set.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(
        platform: Platform,
        direction: NsCursorFrameResizeDirection,
    ) -> NsCursorFrameResizeDirectionSet {
        let _ = direction;
        platform.never()
    }

    /// `AppKit.NSCursor.FrameResizeDirection.Set.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, member: NsCursorFrameResizeDirection) -> bool {
        let _ = member;
        match self.absent {}
    }

    /// `AppKit.NSCursor.FrameResizeDirection.Set.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(
        &mut self,
        member: NsCursorFrameResizeDirection,
    ) -> Option<NsCursorFrameResizeDirection> {
        let _ = member;
        match self.absent {}
    }

    /// `AppKit.NSCursor.FrameResizeDirection.Set.update(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(with:)"))]
    pub fn update(
        &mut self,
        new_member: NsCursorFrameResizeDirection,
    ) -> Option<NsCursorFrameResizeDirection> {
        let _ = new_member;
        match self.absent {}
    }
}

/// `AppKit.NSCursor.FrameResizePosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSCursor.FrameResizePosition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCursorFrameResizePosition(pub usize);

impl NsCursorFrameResizePosition {
    /// `AppKit.NSCursor.FrameResizePosition.top`.
    pub const TOP: NsCursorFrameResizePosition = NsCursorFrameResizePosition(1);

    /// `AppKit.NSCursor.FrameResizePosition.left`.
    pub const LEFT: NsCursorFrameResizePosition = NsCursorFrameResizePosition(2);

    /// `AppKit.NSCursor.FrameResizePosition.bottom`.
    pub const BOTTOM: NsCursorFrameResizePosition = NsCursorFrameResizePosition(4);

    /// `AppKit.NSCursor.FrameResizePosition.right`.
    pub const RIGHT: NsCursorFrameResizePosition = NsCursorFrameResizePosition(8);

    /// `AppKit.NSCursor.FrameResizePosition.topLeft`.
    pub const TOP_LEFT: NsCursorFrameResizePosition = NsCursorFrameResizePosition(3);

    /// `AppKit.NSCursor.FrameResizePosition.topRight`.
    pub const TOP_RIGHT: NsCursorFrameResizePosition = NsCursorFrameResizePosition(9);

    /// `AppKit.NSCursor.FrameResizePosition.bottomLeft`.
    pub const BOTTOM_LEFT: NsCursorFrameResizePosition = NsCursorFrameResizePosition(6);

    /// `AppKit.NSCursor.FrameResizePosition.bottomRight`.
    pub const BOTTOM_RIGHT: NsCursorFrameResizePosition = NsCursorFrameResizePosition(12);
}

/// `AppKit.NSCustomImageRep`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSCustomImageRep"))]
pub struct NsCustomImageRep {
    pub(crate) absent: Absent,
}

impl Clone for NsCustomImageRep {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCustomImageRep {
    /// The value as a `AppKit.NSImageRep`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_image_rep(&self) -> NsImageRep {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCustomImageRep`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCustomImageRep> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCustomImageRep) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCustomImageRep {
    /// `AppKit.NSCustomImageRep.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsCustomImageRep {
        platform.never()
    }

    /// `AppKit.NSCustomImageRep.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsCustomImageRep> {
        let _ = coder;
        platform.never()
    }
}

/// `AppKit.NSCustomTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCustomTouchBarItem", main_actor)
)]
pub struct NsCustomTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCustomTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCustomTouchBarItem {
    /// The value as a `AppKit.NSTouchBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_touch_bar_item(&self) -> NsTouchBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCustomTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCustomTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCustomTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
