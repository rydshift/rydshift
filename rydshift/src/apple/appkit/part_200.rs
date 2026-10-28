// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsMenuItemCell {
    /// `AppKit.NSMenuItemCell.drawKeyEquivalent(withFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawKeyEquivalent(withFrame:in:)")
    )]
    pub fn draw_key_equivalent(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.drawBorderAndBackground(withFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawBorderAndBackground(withFrame:in:)")
    )]
    pub fn draw_border_and_background(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag"))]
    pub fn tag(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItemCell.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag", set))]
    pub fn set_tag(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItemCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsMenuItemCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSMenuItemCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsMenuItemCell {
        main.never()
    }
}

/// `AppKit.NSMenu.PresentationStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSMenu.PresentationStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsMenuPresentationStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "palette"))]
    Palette,
}

/// `AppKit.NSMenu.Properties`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSMenu.Properties"))]
pub struct NsMenuProperties {
    pub(crate) absent: Absent,
}

impl Clone for NsMenuProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
