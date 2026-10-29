// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsControlTint {
    /// `AppKit.NSControlTint.defaultControlTint`.
    pub const DEFAULT_CONTROL_TINT: NsControlTint = NsControlTint(0);

    /// `AppKit.NSControlTint.blueControlTint`.
    pub const BLUE_CONTROL_TINT: NsControlTint = NsControlTint(1);

    /// `AppKit.NSControlTint.graphiteControlTint`.
    pub const GRAPHITE_CONTROL_TINT: NsControlTint = NsControlTint(6);

    /// `AppKit.NSControlTint.clearControlTint`.
    pub const CLEAR_CONTROL_TINT: NsControlTint = NsControlTint(7);
}

/// `AppKit.NSController`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSController"))]
pub struct NsController {
    pub(crate) absent: Absent,
}

impl Clone for NsController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

    /// `AppKit.NSController.objectDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "objectDidBeginEditing(_:)", main_actor)
    )]
    pub fn object_did_begin_editing(&self, main: MainThread, editor: &AnyNsEditor) {
        let _ = editor;
        main.never()
    }

    /// `AppKit.NSController.objectDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "objectDidEndEditing(_:)", main_actor)
    )]
    pub fn object_did_end_editing(&self, main: MainThread, editor: &AnyNsEditor) {
        let _ = editor;
        main.never()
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

    /// `AppKit.NSController.commitEditingWithoutPresentingError()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "commitEditingWithoutPresentingError()", throws, main_actor)
    )]
    pub fn commit_editing_without_presenting_error(&self, main: MainThread) -> Result<(), Error> {
        main.never()
    }

    /// `AppKit.NSController.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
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
