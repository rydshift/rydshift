// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCell {
    /// `AppKit.NSCell.isAccessibilityModal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityModal()"))]
    pub fn is_accessibility_modal(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityModal(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityModal(_:)"))]
    pub fn set_accessibility_modal(&self, accessibility_modal: bool) {
        let _ = accessibility_modal;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityProxy(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityProxy(_:)"))]
    pub fn set_accessibility_proxy(&self, accessibility_proxy: Option<&NsObject>) {
        let _ = accessibility_proxy;
        match self.absent {}
    }

    /// `AppKit.NSCell.isAccessibilityMain()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMain()"))]
    pub fn is_accessibility_main(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityMain(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityMain(_:)"))]
    pub fn set_accessibility_main(&self, accessibility_main: bool) {
        let _ = accessibility_main;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityFullScreenButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFullScreenButton(_:)")
    )]
    pub fn set_accessibility_full_screen_button(
        &self,
        accessibility_full_screen_button: Option<&NsObject>,
    ) {
        let _ = accessibility_full_screen_button;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityGrowArea(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityGrowArea(_:)")
    )]
    pub fn set_accessibility_grow_area(&self, accessibility_grow_area: Option<&NsObject>) {
        let _ = accessibility_grow_area;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityDocument()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityDocument()"))]
    pub fn accessibility_document(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityDocument(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDocument(_:)")
    )]
    pub fn set_accessibility_document(&self, accessibility_document: Option<&str>) {
        let _ = accessibility_document;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityDefaultButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDefaultButton(_:)")
    )]
    pub fn set_accessibility_default_button(
        &self,
        accessibility_default_button: Option<&NsObject>,
    ) {
        let _ = accessibility_default_button;
        match self.absent {}
    }
}

impl NsCell {
    /// `AppKit.NSCell.setAccessibilityCloseButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCloseButton(_:)")
    )]
    pub fn set_accessibility_close_button(&self, accessibility_close_button: Option<&NsObject>) {
        let _ = accessibility_close_button;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityZoomButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityZoomButton(_:)")
    )]
    pub fn set_accessibility_zoom_button(&self, accessibility_zoom_button: Option<&NsObject>) {
        let _ = accessibility_zoom_button;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityMinimizeButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimizeButton(_:)")
    )]
    pub fn set_accessibility_minimize_button(
        &self,
        accessibility_minimize_button: Option<&NsObject>,
    ) {
        let _ = accessibility_minimize_button;
        match self.absent {}
    }

    /// `AppKit.NSCell.isAccessibilityMinimized()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMinimized()"))]
    pub fn is_accessibility_minimized(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityMinimized(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimized(_:)")
    )]
    pub fn set_accessibility_minimized(&self, accessibility_minimized: bool) {
        let _ = accessibility_minimized;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityCustomActions()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityCustomActions()")
    )]
    pub fn accessibility_custom_actions(&self) -> Option<Vec<NsAccessibilityCustomAction>> {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityCustomActions(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCustomActions(_:)")
    )]
    pub fn set_accessibility_custom_actions(
        &self,
        accessibility_custom_actions: Option<&[&NsAccessibilityCustomAction]>,
    ) {
        let _ = accessibility_custom_actions;
        match self.absent {}
    }

    /// `AppKit.NSCell.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<NsUserInterfaceItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: Option<&NsUserInterfaceItemIdentifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSCell.Attribute`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSCell.Attribute"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsCellAttribute {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellDisabled"))]
    CellDisabled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellState"))]
    CellState,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pushInCell"))]
    PushInCell,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellEditable"))]
    CellEditable,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changeGrayCell"))]
    ChangeGrayCell,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellHighlighted"))]
    CellHighlighted,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellLightsByContents"))]
    CellLightsByContents,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellLightsByGray"))]
    CellLightsByGray,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changeBackgroundCell"))]
    ChangeBackgroundCell,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellLightsByBackground"))]
    CellLightsByBackground,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellIsBordered"))]
    CellIsBordered,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellHasOverlappingImage"))]
    CellHasOverlappingImage,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellHasImageHorizontal"))]
    CellHasImageHorizontal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellHasImageOnLeftOrBottom"))]
    CellHasImageOnLeftOrBottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellChangesContents"))]
    CellChangesContents,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellIsInsetButton"))]
    CellIsInsetButton,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cellAllowsMixedState"))]
    CellAllowsMixedState,
}

/// `AppKit.NSCell.CellType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSCell.CellType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsCellCellType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "nullCellType"))]
    NullCellType,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "textCellType"))]
    TextCellType,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "imageCellType"))]
    ImageCellType,
}

/// `AppKit.NSCell.HitResult`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSCell.HitResult"))]
pub struct NsCellHitResult {
    pub(crate) absent: Absent,
}

impl Clone for NsCellHitResult {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
