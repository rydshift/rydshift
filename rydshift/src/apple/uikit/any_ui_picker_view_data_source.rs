// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIPickerViewDataSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPickerViewDataSource", main_actor)
)]
pub struct AnyUiPickerViewDataSource {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPickerViewDataSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPickerViewDataSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPickerViewDataSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPickerViewDataSource {
    /// An object that conforms to `UIKit.UIPickerViewDataSource` by `value`'s impl of `UiPickerViewDataSource`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPickerViewDataSource>(main: MainThread, value: T) -> AnyUiPickerViewDataSource {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPickerViewDataSource`, which a type conforms to through an adapter: `AnyUiPickerViewDataSource::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPickerViewDataSource")
)]
pub trait UiPickerViewDataSource: Sized + 'static {
    /// `UIKit.UIPickerViewDataSource.numberOfComponents(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "numberOfComponents(in:)")
    )]
    fn number_of_components(&self, main: MainThread, picker_view: UiPickerView) -> isize;

    /// `UIKit.UIPickerViewDataSource.pickerView(_:numberOfRowsInComponent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pickerView(_:numberOfRowsInComponent:)")
    )]
    fn picker_view(&self, main: MainThread, picker_view: UiPickerView, component: isize) -> isize;
}

/// `any UIKit.UIPickerViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPickerViewDelegate", main_actor)
)]
pub struct AnyUiPickerViewDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPickerViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPickerViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPickerViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPickerViewDelegate {
    /// An object that conforms to `UIKit.UIPickerViewDelegate` by `value`'s impl of `UiPickerViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPickerViewDelegate>(main: MainThread, value: T) -> AnyUiPickerViewDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPickerViewDelegate`, which a type conforms to through an adapter: `AnyUiPickerViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UIPickerViewDelegate"))]
pub trait UiPickerViewDelegate: Sized + 'static {
    optional_requirement!("pickerView(_:attributedTitleForRow:forComponent:)" fn picker_view_attributed_title_for_row_for_component(&self, main: MainThread, picker_view: UiPickerView, row: isize, component: isize) -> Option<NsAttributedString>);
    optional_requirement!("pickerView(_:didSelectRow:inComponent:)" fn picker_view_did_select_row_in_component(&self, main: MainThread, picker_view: UiPickerView, row: isize, component: isize));
    optional_requirement!("pickerView(_:titleForRow:forComponent:)" fn picker_view_title_for_row_for_component(&self, main: MainThread, picker_view: UiPickerView, row: isize, component: isize) -> Option<String>);
    optional_requirement!("pickerView(_:viewForRow:forComponent:reusing:)" fn picker_view_view_for_row_for_component_reusing(&self, main: MainThread, picker_view: UiPickerView, row: isize, component: isize, view: Option<UiView>) -> UiView);
}

/// `UIKit.UIPinchGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPinchGestureRecognizer", main_actor)
)]
pub struct UiPinchGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPinchGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPinchGestureRecognizer {
    /// The value as a `UIKit.UIGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_gesture_recognizer(&self) -> UiGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPinchGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPinchGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPinchGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}
