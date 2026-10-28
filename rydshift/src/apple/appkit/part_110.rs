// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCursor {
    /// `AppKit.NSCursor.pointingHand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pointingHand"))]
    pub fn pointing_hand(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.closedHand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "closedHand"))]
    pub fn closed_hand(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.openHand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "openHand"))]
    pub fn open_hand(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.iBeam`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "iBeam"))]
    pub fn i_beam(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.iBeamCursorForVerticalLayout`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "iBeamCursorForVerticalLayout")
    )]
    pub fn i_beam_cursor_for_vertical_layout(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.zoomIn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zoomIn"))]
    pub fn zoom_in(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.zoomOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zoomOut"))]
    pub fn zoom_out(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.columnResize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "columnResize"))]
    pub fn column_resize(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.rowResize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rowResize"))]
    pub fn row_resize(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsCursor {
        platform.never()
    }
}

/// `AppKit.NSCursor.FrameResizeDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSCursor.FrameResizeDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsCursorFrameResizeDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inward"))]
    Inward,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "outward"))]
    Outward,
}

/// `AppKit.NSCursor.FrameResizeDirection.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSCursor.FrameResizeDirection.Set")
)]
pub struct NsCursorFrameResizeDirectionSet {
    pub(crate) absent: Absent,
}

impl Clone for NsCursorFrameResizeDirectionSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
    rydshift_tool::apple(cases = "AppKit.NSCursor.FrameResizePosition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsCursorFrameResizePosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topLeft"))]
    TopLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topRight"))]
    TopRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomLeft"))]
    BottomLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomRight"))]
    BottomRight,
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
