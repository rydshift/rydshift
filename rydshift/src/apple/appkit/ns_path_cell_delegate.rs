// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSPathCellDelegate`, which a type conforms to through an adapter: `AnyNsPathCellDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSPathCellDelegate"))]
pub trait NsPathCellDelegate: Sized + 'static {
    /// `AppKit.NSPathCellDelegate.pathCell(_:willDisplay:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pathCell(_:willDisplay:)")
    )]
    fn path_cell_will_display(
        &self,
        main: MainThread,
        path_cell: NsPathCell,
        open_panel: NsOpenPanel,
    ) {
        let _ = (path_cell, open_panel);
        main.never()
    }

    /// `AppKit.NSPathCellDelegate.pathCell(_:willPopUp:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "pathCell(_:willPopUp:)"))]
    fn path_cell_will_pop_up(&self, main: MainThread, path_cell: NsPathCell, menu: NsMenu) {
        let _ = (path_cell, menu);
        main.never()
    }
}

/// `AppKit.NSPathComponentCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPathComponentCell", main_actor)
)]
pub struct NsPathComponentCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPathComponentCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPathComponentCell {
    /// The value as a `AppKit.NSTextFieldCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_field_cell(&self) -> NsTextFieldCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPathComponentCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPathComponentCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPathComponentCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPathComponentCell {
    /// `AppKit.NSPathComponentCell.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathComponentCell.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathComponentCell.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathComponentCell.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url", set))]
    pub fn set_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathComponentCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsPathComponentCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSPathComponentCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsPathComponentCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSPathComponentCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPathComponentCell {
        main.never()
    }
}

/// `AppKit.NSPathControl`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPathControl", main_actor)
)]
pub struct NsPathControl {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPathControl {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPathControl {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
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

    /// The value, where `object` is a `AppKit.NSPathControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPathControl> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPathControl) -> bool {
        let _ = other;
        match self.absent {}
    }
}
