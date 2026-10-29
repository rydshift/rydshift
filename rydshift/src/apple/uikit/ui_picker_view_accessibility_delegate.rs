// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPickerViewAccessibilityDelegate`, which a type conforms to through an adapter: `AnyUiPickerViewAccessibilityDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPickerViewAccessibilityDelegate")
)]
pub trait UiPickerViewAccessibilityDelegate: Sized + 'static {
    /// `UIKit.UIPickerViewAccessibilityDelegate.pickerView(_:accessibilityAttributedHintForComponent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "pickerView(_:accessibilityAttributedHintForComponent:)"
        )
    )]
    fn picker_view_accessibility_attributed_hint_for_component(
        &self,
        main: MainThread,
        picker_view: UiPickerView,
        component: isize,
    ) -> Option<NsAttributedString> {
        let _ = (picker_view, component);
        main.never()
    }

    /// `UIKit.UIPickerViewAccessibilityDelegate.pickerView(_:accessibilityAttributedLabelForComponent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "pickerView(_:accessibilityAttributedLabelForComponent:)"
        )
    )]
    fn picker_view_accessibility_attributed_label_for_component(
        &self,
        main: MainThread,
        picker_view: UiPickerView,
        component: isize,
    ) -> Option<NsAttributedString> {
        let _ = (picker_view, component);
        main.never()
    }

    /// `UIKit.UIPickerViewAccessibilityDelegate.pickerView(_:accessibilityAttributedUserInputLabelsForComponent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "pickerView(_:accessibilityAttributedUserInputLabelsForComponent:)"
        )
    )]
    fn picker_view_accessibility_attributed_user_input_labels_for_component(
        &self,
        main: MainThread,
        picker_view: UiPickerView,
        component: isize,
    ) -> Vec<NsAttributedString> {
        let _ = (picker_view, component);
        main.never()
    }

    /// `UIKit.UIPickerViewAccessibilityDelegate.pickerView(_:accessibilityHintForComponent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pickerView(_:accessibilityHintForComponent:)")
    )]
    fn picker_view_accessibility_hint_for_component(
        &self,
        main: MainThread,
        picker_view: UiPickerView,
        component: isize,
    ) -> Option<String> {
        let _ = (picker_view, component);
        main.never()
    }

    /// `UIKit.UIPickerViewAccessibilityDelegate.pickerView(_:accessibilityLabelForComponent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pickerView(_:accessibilityLabelForComponent:)")
    )]
    fn picker_view_accessibility_label_for_component(
        &self,
        main: MainThread,
        picker_view: UiPickerView,
        component: isize,
    ) -> Option<String> {
        let _ = (picker_view, component);
        main.never()
    }

    /// `UIKit.UIPickerViewAccessibilityDelegate.pickerView(_:accessibilityUserInputLabelsForComponent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "pickerView(_:accessibilityUserInputLabelsForComponent:)"
        )
    )]
    fn picker_view_accessibility_user_input_labels_for_component(
        &self,
        main: MainThread,
        picker_view: UiPickerView,
        component: isize,
    ) -> Vec<String> {
        let _ = (picker_view, component);
        main.never()
    }

    /// `UIKit.UIPickerViewAccessibilityDelegate.pickerView(_:attributedTitleForRow:forComponent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pickerView(_:attributedTitleForRow:forComponent:)")
    )]
    fn picker_view_attributed_title_for_row_for_component(
        &self,
        main: MainThread,
        picker_view: UiPickerView,
        row: isize,
        component: isize,
    ) -> Option<NsAttributedString> {
        let _ = (picker_view, row, component);
        main.never()
    }

    /// `UIKit.UIPickerViewAccessibilityDelegate.pickerView(_:didSelectRow:inComponent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pickerView(_:didSelectRow:inComponent:)")
    )]
    fn picker_view_did_select_row_in_component(
        &self,
        main: MainThread,
        picker_view: UiPickerView,
        row: isize,
        component: isize,
    ) {
        let _ = (picker_view, row, component);
        main.never()
    }

    /// `UIKit.UIPickerViewAccessibilityDelegate.pickerView(_:titleForRow:forComponent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pickerView(_:titleForRow:forComponent:)")
    )]
    fn picker_view_title_for_row_for_component(
        &self,
        main: MainThread,
        picker_view: UiPickerView,
        row: isize,
        component: isize,
    ) -> Option<String> {
        let _ = (picker_view, row, component);
        main.never()
    }

    /// `UIKit.UIPickerViewAccessibilityDelegate.pickerView(_:viewForRow:forComponent:reusing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pickerView(_:viewForRow:forComponent:reusing:)")
    )]
    fn picker_view_view_for_row_for_component_reusing(
        &self,
        main: MainThread,
        picker_view: UiPickerView,
        row: isize,
        component: isize,
        view: Option<UiView>,
    ) -> UiView {
        let _ = (picker_view, row, component, view);
        main.never()
    }
}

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
