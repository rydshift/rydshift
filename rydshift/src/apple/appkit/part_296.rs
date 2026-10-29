// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPathCell {
    /// Sets `AppKit.NSPathCell.pathComponentCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathComponentCells", set))]
    pub fn set_path_component_cells(&self, value: &[&NsPathComponentCell]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.rect(of:withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rect(of:withFrame:in:)"))]
    pub fn rect(&self, cell: &NsPathComponentCell, frame: CgRect, view: &NsView) -> CgRect {
        let _ = (cell, frame, view);
        match self.absent {}
    }

    /// `AppKit.NSPathCell.pathComponentCell(at:withFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "pathComponentCell(at:withFrame:in:)")
    )]
    pub fn path_component_cell(
        &self,
        point: CgPoint,
        frame: CgRect,
        view: &NsView,
    ) -> Option<NsPathComponentCell> {
        let _ = (point, frame, view);
        match self.absent {}
    }

    /// `AppKit.NSPathCell.clickedPathComponentCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clickedPathComponentCell"))]
    pub fn clicked_path_component_cell(&self) -> Option<NsPathComponentCell> {
        match self.absent {}
    }

    /// `AppKit.NSPathCell.mouseEntered(with:frame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mouseEntered(with:frame:in:)")
    )]
    pub fn mouse_entered(&self, event: &NsEvent, frame: CgRect, view: &NsView) {
        let _ = (event, frame, view);
        match self.absent {}
    }

    /// `AppKit.NSPathCell.mouseExited(with:frame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseExited(with:frame:in:)"))]
    pub fn mouse_exited(&self, event: &NsEvent, frame: CgRect, view: &NsView) {
        let _ = (event, frame, view);
        match self.absent {}
    }

    /// `AppKit.NSPathCell.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathCell.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString"))]
    pub fn placeholder_string(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathCell.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString", set))]
    pub fn set_placeholder_string(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsPathCell {
    /// `AppKit.NSPathCell.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString")
    )]
    pub fn placeholder_attributed_string(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathCell.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString", set)
    )]
    pub fn set_placeholder_attributed_string(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPathCell {
        main.never()
    }

    /// `AppKit.NSPathCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsPathCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSPathCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsPathCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSPathCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsPathCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSPathCell.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.panel(_:shouldEnable:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "panel(_:shouldEnable:)"))]
    pub fn panel_should_enable(&self, sender: &NsObject, url: &Url) -> bool {
        let _ = (sender, url);
        match self.absent {}
    }

    /// `AppKit.NSPathCell.panel(_:validate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "panel(_:validate:)", throws))]
    pub fn panel_validate(&self, sender: &NsObject, url: &Url) -> Result<(), Error> {
        let _ = (sender, url);
        match self.absent {}
    }

    /// `AppKit.NSPathCell.panel(_:didChangeToDirectoryURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "panel(_:didChangeToDirectoryURL:)")
    )]
    pub fn panel_did_change_to_directory_url(&self, sender: &NsObject, url: Option<&Url>) {
        let _ = (sender, url);
        match self.absent {}
    }
}

impl NsPathCell {
    /// `AppKit.NSPathCell.panel(_:userEnteredFilename:confirmed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "panel(_:userEnteredFilename:confirmed:)")
    )]
    pub fn panel_user_entered_filename_confirmed(
        &self,
        sender: &NsObject,
        filename: &str,
        ok_flag: bool,
    ) -> Option<String> {
        let _ = (sender, filename, ok_flag);
        match self.absent {}
    }

    /// `AppKit.NSPathCell.panel(_:willExpand:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "panel(_:willExpand:)"))]
    pub fn panel_will_expand(&self, sender: &NsObject, expanding: bool) {
        let _ = (sender, expanding);
        match self.absent {}
    }

    /// `AppKit.NSPathCell.panelSelectionDidChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "panelSelectionDidChange(_:)"))]
    pub fn panel_selection_did_change(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

/// `any AppKit.NSPathCellDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSPathCellDelegate"))]
pub struct AnyNsPathCellDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsPathCellDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsPathCellDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsPathCellDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsPathCellDelegate {
    /// An object that conforms to `AppKit.NSPathCellDelegate` by `value`'s impl of `NsPathCellDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsPathCellDelegate>(main: MainThread, value: T) -> AnyNsPathCellDelegate {
        let _ = value;
        main.never()
    }
}
