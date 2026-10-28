// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsComboBoxCell {
    /// `AppKit.NSComboBoxCell.completes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completes"))]
    pub fn completes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBoxCell.completes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completes", set))]
    pub fn set_completes(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.completedString(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "completedString(_:)"))]
    pub fn completed_string(&self, string: &str) -> Option<String> {
        let _ = string;
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource"))]
    pub fn data_source(&self) -> Option<AnyNsComboBoxCellDataSource> {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBoxCell.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource", set))]
    pub fn set_data_source(&self, value: Option<&AnyNsComboBoxCellDataSource>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.addItem(withObjectValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItem(withObjectValue:)"))]
    pub fn add_item(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.addItems(withObjectValues:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItems(withObjectValues:)"))]
    pub fn add_items(&self, objects: &[&NsObject]) {
        let _ = objects;
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.insertItem(withObjectValue:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertItem(withObjectValue:at:)")
    )]
    pub fn insert_item(&self, object: &NsObject, index: isize) {
        let _ = (object, index);
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.removeItem(withObjectValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeItem(withObjectValue:)")
    )]
    pub fn remove_item_with_object_value(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.removeItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(at:)"))]
    pub fn remove_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }
}

impl NsComboBoxCell {
    /// `AppKit.NSComboBoxCell.removeAllItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllItems()"))]
    pub fn remove_all_items(&self) {
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.selectItem(withObjectValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectItem(withObjectValue:)")
    )]
    pub fn select_item_with_object_value(&self, object: Option<&NsObject>) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.indexOfItem(withObjectValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexOfItem(withObjectValue:)")
    )]
    pub fn index_of_item(&self, object: &NsObject) -> isize {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsComboBoxCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSComboBoxCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsComboBoxCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSComboBoxCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsComboBoxCell {
        main.never()
    }
}

/// `any AppKit.NSComboBoxCellDataSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSComboBoxCellDataSource")
)]
pub struct AnyNsComboBoxCellDataSource {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsComboBoxCellDataSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsComboBoxCellDataSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsComboBoxCellDataSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsComboBoxCellDataSource {
    /// An object that conforms to `AppKit.NSComboBoxCellDataSource` by `value`'s impl of `NsComboBoxCellDataSource`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsComboBoxCellDataSource>(
        main: MainThread,
        value: T,
    ) -> AnyNsComboBoxCellDataSource {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSComboBoxCellDataSource`, which a type conforms to through an adapter: `AnyNsComboBoxCellDataSource::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSComboBoxCellDataSource")
)]
pub trait NsComboBoxCellDataSource: Sized + 'static {}

/// `any AppKit.NSComboBoxDataSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSComboBoxDataSource")
)]
pub struct AnyNsComboBoxDataSource {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsComboBoxDataSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsComboBoxDataSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsComboBoxDataSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsComboBoxDataSource {
    /// An object that conforms to `AppKit.NSComboBoxDataSource` by `value`'s impl of `NsComboBoxDataSource`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsComboBoxDataSource>(main: MainThread, value: T) -> AnyNsComboBoxDataSource {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSComboBoxDataSource`, which a type conforms to through an adapter: `AnyNsComboBoxDataSource::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSComboBoxDataSource")
)]
pub trait NsComboBoxDataSource: Sized + 'static {
    optional_requirement!("comboBox(_:completedString:)" fn combo_box_completed_string(&self, main: MainThread, combo_box: NsComboBox, string: String) -> Option<String>);
    optional_requirement!("comboBox(_:indexOfItemWithStringValue:)" fn combo_box_index_of_item_with_string_value(&self, main: MainThread, combo_box: NsComboBox, string: String) -> isize);
    optional_requirement!("numberOfItems(in:)" fn number_of_items(&self, main: MainThread, combo_box: NsComboBox) -> isize);
}
