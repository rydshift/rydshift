// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIAccessibilityContainerDataTable`, which a type conforms to through an adapter: `AnyUiAccessibilityContainerDataTable::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIAccessibilityContainerDataTable")
)]
pub trait UiAccessibilityContainerDataTable: Sized + 'static {
    /// `UIKit.UIAccessibilityContainerDataTable.accessibilityColumnCount()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityColumnCount()")
    )]
    fn accessibility_column_count(&self, main: MainThread) -> isize;

    /// `UIKit.UIAccessibilityContainerDataTable.accessibilityDataTableCellElement(forRow:column:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityDataTableCellElement(forRow:column:)")
    )]
    fn accessibility_data_table_cell_element(
        &self,
        main: MainThread,
        row: isize,
        column: isize,
    ) -> Option<AnyUiAccessibilityContainerDataTableCell>;

    optional_requirement!("accessibilityHeaderElements(forColumn:)" fn accessibility_header_elements_for_column(&self, main: MainThread, column: isize) -> Option<Vec<AnyUiAccessibilityContainerDataTableCell>>);
    optional_requirement!("accessibilityHeaderElements(forRow:)" fn accessibility_header_elements_for_row(&self, main: MainThread, row: isize) -> Option<Vec<AnyUiAccessibilityContainerDataTableCell>>);

    /// `UIKit.UIAccessibilityContainerDataTable.accessibilityRowCount()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityRowCount()")
    )]
    fn accessibility_row_count(&self, main: MainThread) -> isize;
}

/// `any UIKit.UIAccessibilityContainerDataTableCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIAccessibilityContainerDataTableCell", main_actor)
)]
pub struct AnyUiAccessibilityContainerDataTableCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiAccessibilityContainerDataTableCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiAccessibilityContainerDataTableCell {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiAccessibilityContainerDataTableCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiAccessibilityContainerDataTableCell {
    /// An object that conforms to `UIKit.UIAccessibilityContainerDataTableCell` by `value`'s impl of `UiAccessibilityContainerDataTableCell`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiAccessibilityContainerDataTableCell>(
        main: MainThread,
        value: T,
    ) -> AnyUiAccessibilityContainerDataTableCell {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIAccessibilityContainerDataTableCell`, which a type conforms to through an adapter: `AnyUiAccessibilityContainerDataTableCell::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIAccessibilityContainerDataTableCell")
)]
pub trait UiAccessibilityContainerDataTableCell: Sized + 'static {
    /// `UIKit.UIAccessibilityContainerDataTableCell.accessibilityColumnRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityColumnRange()")
    )]
    fn accessibility_column_range(&self, main: MainThread) -> NsRange;

    /// `UIKit.UIAccessibilityContainerDataTableCell.accessibilityRowRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityRowRange()")
    )]
    fn accessibility_row_range(&self, main: MainThread) -> NsRange;
}

/// `UIKit.UIAccessibilityContainerType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIAccessibilityContainerType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityContainerType(pub isize);

impl UiAccessibilityContainerType {
    /// `UIKit.UIAccessibilityContainerType.none`.
    pub const NONE: UiAccessibilityContainerType = UiAccessibilityContainerType(0);

    /// `UIKit.UIAccessibilityContainerType.dataTable`.
    pub const DATA_TABLE: UiAccessibilityContainerType = UiAccessibilityContainerType(1);

    /// `UIKit.UIAccessibilityContainerType.list`.
    pub const LIST: UiAccessibilityContainerType = UiAccessibilityContainerType(2);

    /// `UIKit.UIAccessibilityContainerType.landmark`.
    pub const LANDMARK: UiAccessibilityContainerType = UiAccessibilityContainerType(3);

    /// `UIKit.UIAccessibilityContainerType.semanticGroup`.
    pub const SEMANTIC_GROUP: UiAccessibilityContainerType = UiAccessibilityContainerType(4);
}

/// `any UIKit.UIAccessibilityContentSizeCategoryImageAdjusting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIAccessibilityContentSizeCategoryImageAdjusting")
)]
pub struct AnyUiAccessibilityContentSizeCategoryImageAdjusting {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiAccessibilityContentSizeCategoryImageAdjusting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiAccessibilityContentSizeCategoryImageAdjusting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiAccessibilityContentSizeCategoryImageAdjusting) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIAccessibilityContrast`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIAccessibilityContrast"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityContrast(pub isize);

impl UiAccessibilityContrast {
    /// `UIKit.UIAccessibilityContrast.unspecified`.
    pub const UNSPECIFIED: UiAccessibilityContrast = UiAccessibilityContrast(-1);

    /// `UIKit.UIAccessibilityContrast.normal`.
    pub const NORMAL: UiAccessibilityContrast = UiAccessibilityContrast(0);

    /// `UIKit.UIAccessibilityContrast.high`.
    pub const HIGH: UiAccessibilityContrast = UiAccessibilityContrast(1);
}

/// `UIKit.UIAccessibilityCustomAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAccessibilityCustomAction", main_actor)
)]
pub struct UiAccessibilityCustomAction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAccessibilityCustomAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAccessibilityCustomAction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIAccessibilityCustomAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAccessibilityCustomAction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAccessibilityCustomAction) -> bool {
        let _ = other;
        match self.absent {}
    }
}
