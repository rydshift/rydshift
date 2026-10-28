// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCell {
    /// Sets `AppKit.NSCell.backgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundStyle", set))]
    pub fn set_background_style(&self, value: NsViewBackgroundStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.interiorBackgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interiorBackgroundStyle"))]
    pub fn interior_background_style(&self) -> NsViewBackgroundStyle {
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

impl NsCellHitResult {
    /// `AppKit.NSCell.HitResult.contentArea`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "contentArea", main_actor)
    )]
    pub fn content_area(main: MainThread) -> NsCellHitResult {
        main.never()
    }

    /// `AppKit.NSCell.HitResult.editableTextArea`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "editableTextArea", main_actor)
    )]
    pub fn editable_text_area(main: MainThread) -> NsCellHitResult {
        main.never()
    }

    /// `AppKit.NSCell.HitResult.trackableArea`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "trackableArea", main_actor)
    )]
    pub fn trackable_area(main: MainThread) -> NsCellHitResult {
        main.never()
    }
}

/// `AppKit.NSCell.StyleMask`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSCell.StyleMask"))]
pub struct NsCellStyleMask {
    pub(crate) absent: Absent,
}

impl Clone for NsCellStyleMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCellStyleMask {
    /// `AppKit.NSCell.StyleMask.contentsCellMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "contentsCellMask", main_actor)
    )]
    pub fn contents_cell_mask(main: MainThread) -> NsCellStyleMask {
        main.never()
    }

    /// `AppKit.NSCell.StyleMask.pushInCellMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pushInCellMask", main_actor)
    )]
    pub fn push_in_cell_mask(main: MainThread) -> NsCellStyleMask {
        main.never()
    }

    /// `AppKit.NSCell.StyleMask.changeGrayCellMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "changeGrayCellMask", main_actor)
    )]
    pub fn change_gray_cell_mask(main: MainThread) -> NsCellStyleMask {
        main.never()
    }

    /// `AppKit.NSCell.StyleMask.changeBackgroundCellMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "changeBackgroundCellMask", main_actor)
    )]
    pub fn change_background_cell_mask(main: MainThread) -> NsCellStyleMask {
        main.never()
    }
}

/// `AppKit.NSCharacterCollection`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSCharacterCollection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsCharacterCollection {
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "identityMappingCharacterCollection")
    )]
    IdentityMappingCharacterCollection,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "adobeCNS1CharacterCollection"))]
    AdobeCns1CharacterCollection,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "adobeGB1CharacterCollection"))]
    AdobeGb1CharacterCollection,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "adobeJapan1CharacterCollection")
    )]
    AdobeJapan1CharacterCollection,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "adobeJapan2CharacterCollection")
    )]
    AdobeJapan2CharacterCollection,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "adobeKorea1CharacterCollection")
    )]
    AdobeKorea1CharacterCollection,
}
