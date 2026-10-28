// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsController {
    /// `AppKit.NSController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsController {
        platform.never()
    }

    /// `AppKit.NSController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsController> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSController.discardEditing()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "discardEditing()", main_actor)
    )]
    pub fn discard_editing(&self, main: MainThread) {
        main.never()
    }

    /// `AppKit.NSController.commitEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "commitEditing()", main_actor))]
    pub fn commit_editing(&self, main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSController.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing"))]
    pub fn is_editing(&self) -> bool {
        match self.absent {}
    }
}

/// `AppKit.NSCursor`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSCursor"))]
pub struct NsCursor {
    pub(crate) absent: Absent,
}

impl Clone for NsCursor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCursor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCursor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCursor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCursor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCursor {
    /// `AppKit.NSCursor.columnResize(directions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "columnResize(directions:)")
    )]
    pub fn column_resize_directions(
        platform: Platform,
        directions: &NsHorizontalDirectionSet,
    ) -> NsCursor {
        let _ = directions;
        platform.never()
    }

    /// `AppKit.NSCursor.rowResize(directions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "rowResize(directions:)")
    )]
    pub fn row_resize_directions(
        platform: Platform,
        directions: &NsVerticalDirectionSet,
    ) -> NsCursor {
        let _ = directions;
        platform.never()
    }

    /// `AppKit.NSCursor.frameResize(position:directions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "frameResize(position:directions:)")
    )]
    pub fn frame_resize(
        platform: Platform,
        position: NsCursorFrameResizePosition,
        directions: &NsCursorFrameResizeDirectionSet,
    ) -> NsCursor {
        let _ = (position, directions);
        platform.never()
    }

    /// `AppKit.NSCursor.init(image:hotSpot:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(image:hotSpot:)"))]
    pub fn with_image_hot_spot(
        platform: Platform,
        new_image: &NsImage,
        point: CgPoint,
    ) -> NsCursor {
        let _ = (new_image, point);
        platform.never()
    }

    /// `AppKit.NSCursor.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsCursor {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSCursor.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> NsImage {
        match self.absent {}
    }

    /// `AppKit.NSCursor.hotSpot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hotSpot"))]
    pub fn hot_spot(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSCursor.hide()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "hide()"))]
    pub fn hide(platform: Platform) {
        platform.never()
    }

    /// `AppKit.NSCursor.unhide()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "unhide()"))]
    pub fn unhide(platform: Platform) {
        platform.never()
    }

    /// `AppKit.NSCursor.setHiddenUntilMouseMoves(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "setHiddenUntilMouseMoves(_:)")
    )]
    pub fn set_hidden_until_mouse_moves(platform: Platform, flag: bool) {
        let _ = flag;
        platform.never()
    }
}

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
