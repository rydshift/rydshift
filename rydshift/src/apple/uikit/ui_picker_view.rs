// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPickerView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPickerView", main_actor)
)]
pub struct UiPickerView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPickerView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPickerView {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPickerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPickerView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPickerView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPickerView {
    /// `UIKit.UIPickerView.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource"))]
    pub fn data_source(&self) -> Option<AnyUiPickerViewDataSource> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPickerView.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource", set))]
    pub fn set_data_source(&self, value: Option<&AnyUiPickerViewDataSource>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPickerView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPickerViewDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPickerView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPickerViewDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPickerView.numberOfComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfComponents"))]
    pub fn number_of_components(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIPickerView.numberOfRows(inComponent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "numberOfRows(inComponent:)"))]
    pub fn number_of_rows(&self, component: isize) -> isize {
        let _ = component;
        match self.absent {}
    }

    /// `UIKit.UIPickerView.rowSize(forComponent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rowSize(forComponent:)"))]
    pub fn row_size(&self, component: isize) -> CgSize {
        let _ = component;
        match self.absent {}
    }

    /// `UIKit.UIPickerView.view(forRow:forComponent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "view(forRow:forComponent:)"))]
    pub fn view(&self, row: isize, component: isize) -> Option<UiView> {
        let _ = (row, component);
        match self.absent {}
    }

    /// `UIKit.UIPickerView.reloadAllComponents()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadAllComponents()"))]
    pub fn reload_all_components(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPickerView.reloadComponent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadComponent(_:)"))]
    pub fn reload_component(&self, component: isize) {
        let _ = component;
        match self.absent {}
    }
}

impl UiPickerView {
    /// `UIKit.UIPickerView.selectRow(_:inComponent:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectRow(_:inComponent:animated:)")
    )]
    pub fn select_row(&self, row: isize, component: isize, animated: bool) {
        let _ = (row, component, animated);
        match self.absent {}
    }

    /// `UIKit.UIPickerView.selectedRow(inComponent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectedRow(inComponent:)"))]
    pub fn selected_row(&self, component: isize) -> isize {
        let _ = component;
        match self.absent {}
    }

    /// `UIKit.UIPickerView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiPickerView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIPickerView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPickerView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIPickerView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPickerView {
        main.never()
    }
}

/// `any UIKit.UIPickerViewAccessibilityDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPickerViewAccessibilityDelegate", main_actor)
)]
pub struct AnyUiPickerViewAccessibilityDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPickerViewAccessibilityDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPickerViewAccessibilityDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPickerViewAccessibilityDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPickerViewAccessibilityDelegate {
    /// An object that conforms to `UIKit.UIPickerViewAccessibilityDelegate` by `value`'s impl of `UiPickerViewAccessibilityDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPickerViewAccessibilityDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiPickerViewAccessibilityDelegate {
        let _ = value;
        main.never()
    }
}
