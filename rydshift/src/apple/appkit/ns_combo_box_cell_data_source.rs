// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    /// `AppKit.NSComboBoxDataSource.comboBox(_:completedString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "comboBox(_:completedString:)")
    )]
    fn combo_box_completed_string(
        &self,
        main: MainThread,
        combo_box: NsComboBox,
        string: String,
    ) -> Option<String> {
        let _ = (combo_box, string);
        main.never()
    }

    /// `AppKit.NSComboBoxDataSource.comboBox(_:indexOfItemWithStringValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "comboBox(_:indexOfItemWithStringValue:)")
    )]
    fn combo_box_index_of_item_with_string_value(
        &self,
        main: MainThread,
        combo_box: NsComboBox,
        string: String,
    ) -> isize {
        let _ = (combo_box, string);
        main.never()
    }

    /// `AppKit.NSComboBoxDataSource.numberOfItems(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "numberOfItems(in:)"))]
    fn number_of_items(&self, main: MainThread, combo_box: NsComboBox) -> isize {
        let _ = combo_box;
        main.never()
    }
}

/// `any AppKit.NSComboBoxDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSComboBoxDelegate"))]
pub struct AnyNsComboBoxDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsComboBoxDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsComboBoxDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsComboBoxDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsComboBoxDelegate {
    /// An object that conforms to `AppKit.NSComboBoxDelegate` by `value`'s impl of `NsComboBoxDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsComboBoxDelegate>(main: MainThread, value: T) -> AnyNsComboBoxDelegate {
        let _ = value;
        main.never()
    }
}
