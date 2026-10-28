// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSBrowserCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSBrowserCell", main_actor)
)]
pub struct NsBrowserCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsBrowserCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsBrowserCell {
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

    /// The value, where `object` is a `AppKit.NSBrowserCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsBrowserCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsBrowserCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsBrowserCell {
    /// `AppKit.NSBrowserCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsBrowserCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSBrowserCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsBrowserCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSBrowserCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsBrowserCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSBrowserCell.branchImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "branchImage"))]
    pub fn branch_image(main: MainThread) -> Option<NsImage> {
        main.never()
    }

    /// `AppKit.NSBrowserCell.highlightedBranchImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "highlightedBranchImage")
    )]
    pub fn highlighted_branch_image(main: MainThread) -> Option<NsImage> {
        main.never()
    }

    /// `AppKit.NSBrowserCell.highlightColor(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "highlightColor(in:)"))]
    pub fn highlight_color(&self, control_view: &NsView) -> Option<NsColor> {
        let _ = control_view;
        match self.absent {}
    }

    /// `AppKit.NSBrowserCell.isLeaf`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLeaf"))]
    pub fn is_leaf(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowserCell.isLeaf`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLeaf", set))]
    pub fn set_is_leaf(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowserCell.isLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLoaded"))]
    pub fn is_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowserCell.isLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLoaded", set))]
    pub fn set_is_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsBrowserCell {
    /// `AppKit.NSBrowserCell.reset()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reset()"))]
    pub fn reset(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBrowserCell.set()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set()"))]
    pub fn set(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBrowserCell.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowserCell.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowserCell.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateImage"))]
    pub fn alternate_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowserCell.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateImage", set))]
    pub fn set_alternate_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowserCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsBrowserCell {
        main.never()
    }
}

/// `AppKit.NSBrowser.ColumnResizingType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSBrowser.ColumnResizingType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBrowserColumnResizingType(pub usize);

impl NsBrowserColumnResizingType {
    /// `AppKit.NSBrowser.ColumnResizingType.noColumnResizing`.
    pub const NO_COLUMN_RESIZING: NsBrowserColumnResizingType = NsBrowserColumnResizingType(0);

    /// `AppKit.NSBrowser.ColumnResizingType.autoColumnResizing`.
    pub const AUTO_COLUMN_RESIZING: NsBrowserColumnResizingType = NsBrowserColumnResizingType(1);

    /// `AppKit.NSBrowser.ColumnResizingType.userColumnResizing`.
    pub const USER_COLUMN_RESIZING: NsBrowserColumnResizingType = NsBrowserColumnResizingType(2);
}

/// `any AppKit.NSBrowserDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSBrowserDelegate"))]
pub struct AnyNsBrowserDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsBrowserDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsBrowserDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsBrowserDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsBrowserDelegate {
    /// An object that conforms to `AppKit.NSBrowserDelegate` by `value`'s impl of `NsBrowserDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsBrowserDelegate>(main: MainThread, value: T) -> AnyNsBrowserDelegate {
        let _ = value;
        main.never()
    }
}
