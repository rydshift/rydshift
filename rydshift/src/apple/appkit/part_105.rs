// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCellAttribute {
    /// `AppKit.NSCell.Attribute.cellDisabled`.
    pub const CELL_DISABLED: NsCellAttribute = NsCellAttribute(0);

    /// `AppKit.NSCell.Attribute.cellState`.
    pub const CELL_STATE: NsCellAttribute = NsCellAttribute(1);

    /// `AppKit.NSCell.Attribute.pushInCell`.
    pub const PUSH_IN_CELL: NsCellAttribute = NsCellAttribute(2);

    /// `AppKit.NSCell.Attribute.cellEditable`.
    pub const CELL_EDITABLE: NsCellAttribute = NsCellAttribute(3);

    /// `AppKit.NSCell.Attribute.changeGrayCell`.
    pub const CHANGE_GRAY_CELL: NsCellAttribute = NsCellAttribute(4);

    /// `AppKit.NSCell.Attribute.cellHighlighted`.
    pub const CELL_HIGHLIGHTED: NsCellAttribute = NsCellAttribute(5);

    /// `AppKit.NSCell.Attribute.cellLightsByContents`.
    pub const CELL_LIGHTS_BY_CONTENTS: NsCellAttribute = NsCellAttribute(6);

    /// `AppKit.NSCell.Attribute.cellLightsByGray`.
    pub const CELL_LIGHTS_BY_GRAY: NsCellAttribute = NsCellAttribute(7);

    /// `AppKit.NSCell.Attribute.changeBackgroundCell`.
    pub const CHANGE_BACKGROUND_CELL: NsCellAttribute = NsCellAttribute(8);

    /// `AppKit.NSCell.Attribute.cellLightsByBackground`.
    pub const CELL_LIGHTS_BY_BACKGROUND: NsCellAttribute = NsCellAttribute(9);

    /// `AppKit.NSCell.Attribute.cellIsBordered`.
    pub const CELL_IS_BORDERED: NsCellAttribute = NsCellAttribute(10);

    /// `AppKit.NSCell.Attribute.cellHasOverlappingImage`.
    pub const CELL_HAS_OVERLAPPING_IMAGE: NsCellAttribute = NsCellAttribute(11);

    /// `AppKit.NSCell.Attribute.cellHasImageHorizontal`.
    pub const CELL_HAS_IMAGE_HORIZONTAL: NsCellAttribute = NsCellAttribute(12);

    /// `AppKit.NSCell.Attribute.cellHasImageOnLeftOrBottom`.
    pub const CELL_HAS_IMAGE_ON_LEFT_OR_BOTTOM: NsCellAttribute = NsCellAttribute(13);

    /// `AppKit.NSCell.Attribute.cellChangesContents`.
    pub const CELL_CHANGES_CONTENTS: NsCellAttribute = NsCellAttribute(14);

    /// `AppKit.NSCell.Attribute.cellIsInsetButton`.
    pub const CELL_IS_INSET_BUTTON: NsCellAttribute = NsCellAttribute(15);

    /// `AppKit.NSCell.Attribute.cellAllowsMixedState`.
    pub const CELL_ALLOWS_MIXED_STATE: NsCellAttribute = NsCellAttribute(16);
}

/// `AppKit.NSCell.CellType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSCell.CellType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCellCellType(pub usize);

impl NsCellCellType {
    /// `AppKit.NSCell.CellType.nullCellType`.
    pub const NULL_CELL_TYPE: NsCellCellType = NsCellCellType(0);

    /// `AppKit.NSCell.CellType.textCellType`.
    pub const TEXT_CELL_TYPE: NsCellCellType = NsCellCellType(1);

    /// `AppKit.NSCell.CellType.imageCellType`.
    pub const IMAGE_CELL_TYPE: NsCellCellType = NsCellCellType(2);
}

/// `AppKit.NSCell.HitResult`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSCell.HitResult", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCellHitResult(pub usize);

impl std::ops::BitOr for NsCellHitResult {
    type Output = NsCellHitResult;

    fn bitor(self, other: NsCellHitResult) -> NsCellHitResult {
        NsCellHitResult(self.0 | other.0)
    }
}

impl NsCellHitResult {
    /// `AppKit.NSCell.HitResult.contentArea`.
    pub const CONTENT_AREA: NsCellHitResult = NsCellHitResult(1);

    /// `AppKit.NSCell.HitResult.editableTextArea`.
    pub const EDITABLE_TEXT_AREA: NsCellHitResult = NsCellHitResult(2);

    /// `AppKit.NSCell.HitResult.trackableArea`.
    pub const TRACKABLE_AREA: NsCellHitResult = NsCellHitResult(4);
}

/// `AppKit.NSCell.StyleMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSCell.StyleMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCellStyleMask(pub usize);

impl std::ops::BitOr for NsCellStyleMask {
    type Output = NsCellStyleMask;

    fn bitor(self, other: NsCellStyleMask) -> NsCellStyleMask {
        NsCellStyleMask(self.0 | other.0)
    }
}

impl NsCellStyleMask {
    /// `AppKit.NSCell.StyleMask.contentsCellMask`.
    pub const CONTENTS_CELL_MASK: NsCellStyleMask = NsCellStyleMask(1);

    /// `AppKit.NSCell.StyleMask.pushInCellMask`.
    pub const PUSH_IN_CELL_MASK: NsCellStyleMask = NsCellStyleMask(2);

    /// `AppKit.NSCell.StyleMask.changeGrayCellMask`.
    pub const CHANGE_GRAY_CELL_MASK: NsCellStyleMask = NsCellStyleMask(4);

    /// `AppKit.NSCell.StyleMask.changeBackgroundCellMask`.
    pub const CHANGE_BACKGROUND_CELL_MASK: NsCellStyleMask = NsCellStyleMask(8);
}

/// `any AppKit.NSChangeSpelling`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSChangeSpelling"))]
pub struct AnyNsChangeSpelling {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsChangeSpelling {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsChangeSpelling {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsChangeSpelling) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSCharacterCollection`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSCharacterCollection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCharacterCollection(pub usize);

impl NsCharacterCollection {
    /// `AppKit.NSCharacterCollection.identityMappingCharacterCollection`.
    pub const IDENTITY_MAPPING_CHARACTER_COLLECTION: NsCharacterCollection =
        NsCharacterCollection(0);

    /// `AppKit.NSCharacterCollection.adobeCNS1CharacterCollection`.
    pub const ADOBE_CNS_1_CHARACTER_COLLECTION: NsCharacterCollection = NsCharacterCollection(1);

    /// `AppKit.NSCharacterCollection.adobeGB1CharacterCollection`.
    pub const ADOBE_GB_1_CHARACTER_COLLECTION: NsCharacterCollection = NsCharacterCollection(2);

    /// `AppKit.NSCharacterCollection.adobeJapan1CharacterCollection`.
    pub const ADOBE_JAPAN_1_CHARACTER_COLLECTION: NsCharacterCollection = NsCharacterCollection(3);

    /// `AppKit.NSCharacterCollection.adobeJapan2CharacterCollection`.
    pub const ADOBE_JAPAN_2_CHARACTER_COLLECTION: NsCharacterCollection = NsCharacterCollection(4);

    /// `AppKit.NSCharacterCollection.adobeKorea1CharacterCollection`.
    pub const ADOBE_KOREA_1_CHARACTER_COLLECTION: NsCharacterCollection = NsCharacterCollection(5);
}
