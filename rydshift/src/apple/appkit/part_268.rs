// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPathCell {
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
}

impl NsPathCell {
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
