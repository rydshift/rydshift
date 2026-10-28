// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCursor {
    /// `AppKit.NSCursor.push()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "push()"))]
    pub fn push(&self) {
        match self.absent {}
    }

    /// `AppKit.NSCursor.set()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set()"))]
    pub fn set(&self) {
        match self.absent {}
    }

    /// `AppKit.NSCursor.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.arrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "arrow"))]
    pub fn arrow(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.crosshair`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "crosshair"))]
    pub fn crosshair(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.disappearingItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disappearingItem"))]
    pub fn disappearing_item(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.operationNotAllowed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "operationNotAllowed")
    )]
    pub fn operation_not_allowed(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.dragLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dragLink"))]
    pub fn drag_link(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.dragCopy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dragCopy"))]
    pub fn drag_copy(platform: Platform) -> NsCursor {
        platform.never()
    }

    /// `AppKit.NSCursor.contextualMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contextualMenu"))]
    pub fn contextual_menu(platform: Platform) -> NsCursor {
        platform.never()
    }
}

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

impl NsCursor {
    /// `AppKit.NSCursor.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSCursor.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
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
