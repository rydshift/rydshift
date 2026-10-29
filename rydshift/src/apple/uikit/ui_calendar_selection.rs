// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICalendarSelection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICalendarSelection", main_actor)
)]
pub struct UiCalendarSelection {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCalendarSelection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCalendarSelection {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICalendarSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCalendarSelection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCalendarSelection) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCalendarSelection {
    /// `UIKit.UICalendarSelection.updateSelectableDates()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateSelectableDates()"))]
    pub fn update_selectable_dates(&self) {
        match self.absent {}
    }

    /// `UIKit.UICalendarSelection.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCalendarSelection {
        main.never()
    }
}

/// `UIKit.UICalendarSelectionMultiDate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICalendarSelectionMultiDate", main_actor)
)]
pub struct UiCalendarSelectionMultiDate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCalendarSelectionMultiDate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCalendarSelectionMultiDate {
    /// The value as a `UIKit.UICalendarSelection`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_calendar_selection(&self) -> UiCalendarSelection {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICalendarSelectionMultiDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCalendarSelectionMultiDate> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCalendarSelectionMultiDate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCalendarSelectionMultiDate {
    /// `UIKit.UICalendarSelectionMultiDate.selectedDates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedDates"))]
    pub fn selected_dates(&self) -> Vec<DateComponents> {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarSelectionMultiDate.selectedDates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedDates", set))]
    pub fn set_selected_dates(&self, value: &[&DateComponents]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarSelectionMultiDate.setSelectedDates(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setSelectedDates(_:animated:)")
    )]
    pub fn set_selected_dates_animated(&self, selected_dates: &[&DateComponents], animated: bool) {
        let _ = (selected_dates, animated);
        match self.absent {}
    }

    /// `UIKit.UICalendarSelectionMultiDate.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiCalendarSelectionMultiDateDelegate> {
        match self.absent {}
    }

    /// `UIKit.UICalendarSelectionMultiDate.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: Option<&AnyUiCalendarSelectionMultiDateDelegate>,
    ) -> UiCalendarSelectionMultiDate {
        let _ = delegate;
        main.never()
    }

    /// `UIKit.UICalendarSelectionMultiDate.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCalendarSelectionMultiDate {
        main.never()
    }
}

/// `any UIKit.UICalendarSelectionMultiDateDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICalendarSelectionMultiDateDelegate", main_actor)
)]
pub struct AnyUiCalendarSelectionMultiDateDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCalendarSelectionMultiDateDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCalendarSelectionMultiDateDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCalendarSelectionMultiDateDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiCalendarSelectionMultiDateDelegate {
    /// An object that conforms to `UIKit.UICalendarSelectionMultiDateDelegate` by `value`'s impl of `UiCalendarSelectionMultiDateDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiCalendarSelectionMultiDateDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiCalendarSelectionMultiDateDelegate {
        let _ = value;
        main.never()
    }
}
