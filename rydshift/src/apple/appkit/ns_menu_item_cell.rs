// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSMenuItemCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSMenuItemCell", main_actor)
)]
pub struct NsMenuItemCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsMenuItemCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsMenuItemCell {
    /// The value as a `AppKit.NSButtonCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_button_cell(&self) -> NsButtonCell {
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

    /// The value, where `object` is a `AppKit.NSMenuItemCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMenuItemCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMenuItemCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMenuItemCell {
    /// `AppKit.NSMenuItemCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsMenuItemCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSMenuItemCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsMenuItemCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSMenuItemCell.menuItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuItem"))]
    pub fn menu_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItemCell.menuItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuItem", set))]
    pub fn set_menu_item(&self, value: Option<&NsMenuItem>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.needsSizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsSizing"))]
    pub fn needs_sizing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItemCell.needsSizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsSizing", set))]
    pub fn set_needs_sizing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.calcSize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "calcSize()"))]
    pub fn calc_size(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.needsDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsDisplay"))]
    pub fn needs_display(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItemCell.needsDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsDisplay", set))]
    pub fn set_needs_display(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.stateImageWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stateImageWidth"))]
    pub fn state_image_width(&self) -> f64 {
        match self.absent {}
    }
}

impl NsMenuItemCell {
    /// `AppKit.NSMenuItemCell.imageWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageWidth"))]
    pub fn image_width(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.titleWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleWidth"))]
    pub fn title_width(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.keyEquivalentWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalentWidth"))]
    pub fn key_equivalent_width(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.stateImageRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stateImageRect(forBounds:)"))]
    pub fn state_image_rect(&self, cell_frame: CgRect) -> CgRect {
        let _ = cell_frame;
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.titleRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "titleRect(forBounds:)"))]
    pub fn title_rect(&self, cell_frame: CgRect) -> CgRect {
        let _ = cell_frame;
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.keyEquivalentRect(forBounds:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "keyEquivalentRect(forBounds:)")
    )]
    pub fn key_equivalent_rect(&self, cell_frame: CgRect) -> CgRect {
        let _ = cell_frame;
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.drawSeparatorItem(withFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawSeparatorItem(withFrame:in:)")
    )]
    pub fn draw_separator_item(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.drawStateImage(withFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawStateImage(withFrame:in:)")
    )]
    pub fn draw_state_image(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.drawImage(withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawImage(withFrame:in:)"))]
    pub fn draw_image(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.drawTitle(withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawTitle(withFrame:in:)"))]
    pub fn draw_title(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }
}
