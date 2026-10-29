// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICalendarSelectionMultiDateDelegate`, which a type conforms to through an adapter: `AnyUiCalendarSelectionMultiDateDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UICalendarSelectionMultiDateDelegate")
)]
pub trait UiCalendarSelectionMultiDateDelegate: Sized + 'static {
    /// `UIKit.UICalendarSelectionMultiDateDelegate.multiDateSelection(_:canDeselectDate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "multiDateSelection(_:canDeselectDate:)")
    )]
    fn multi_date_selection_can_deselect_date(
        &self,
        main: MainThread,
        selection: UiCalendarSelectionMultiDate,
        date_components: DateComponents,
    ) -> bool {
        let _ = (selection, date_components);
        main.never()
    }

    /// `UIKit.UICalendarSelectionMultiDateDelegate.multiDateSelection(_:canSelectDate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "multiDateSelection(_:canSelectDate:)")
    )]
    fn multi_date_selection_can_select_date(
        &self,
        main: MainThread,
        selection: UiCalendarSelectionMultiDate,
        date_components: DateComponents,
    ) -> bool {
        let _ = (selection, date_components);
        main.never()
    }

    /// `UIKit.UICalendarSelectionMultiDateDelegate.multiDateSelection(_:didDeselectDate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "multiDateSelection(_:didDeselectDate:)")
    )]
    fn multi_date_selection_did_deselect_date(
        &self,
        main: MainThread,
        selection: UiCalendarSelectionMultiDate,
        date_components: DateComponents,
    );

    /// `UIKit.UICalendarSelectionMultiDateDelegate.multiDateSelection(_:didSelectDate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "multiDateSelection(_:didSelectDate:)")
    )]
    fn multi_date_selection_did_select_date(
        &self,
        main: MainThread,
        selection: UiCalendarSelectionMultiDate,
        date_components: DateComponents,
    );
}

/// `UIKit.UICalendarSelectionSingleDate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICalendarSelectionSingleDate", main_actor)
)]
pub struct UiCalendarSelectionSingleDate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCalendarSelectionSingleDate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCalendarSelectionSingleDate {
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

    /// The value, where `object` is a `UIKit.UICalendarSelectionSingleDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCalendarSelectionSingleDate> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCalendarSelectionSingleDate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCalendarSelectionSingleDate {
    /// `UIKit.UICalendarSelectionSingleDate.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiCalendarSelectionSingleDateDelegate> {
        match self.absent {}
    }

    /// `UIKit.UICalendarSelectionSingleDate.selectedDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedDate"))]
    pub fn selected_date(&self) -> Option<DateComponents> {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarSelectionSingleDate.selectedDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedDate", set))]
    pub fn set_selected_date(&self, value: Option<&DateComponents>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarSelectionSingleDate.setSelected(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelected(_:animated:)"))]
    pub fn set_selected(&self, selected_date: Option<&DateComponents>, animated: bool) {
        let _ = (selected_date, animated);
        match self.absent {}
    }

    /// `UIKit.UICalendarSelectionSingleDate.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: Option<&AnyUiCalendarSelectionSingleDateDelegate>,
    ) -> UiCalendarSelectionSingleDate {
        let _ = delegate;
        main.never()
    }

    /// `UIKit.UICalendarSelectionSingleDate.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCalendarSelectionSingleDate {
        main.never()
    }
}

/// `any UIKit.UICalendarSelectionSingleDateDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICalendarSelectionSingleDateDelegate", main_actor)
)]
pub struct AnyUiCalendarSelectionSingleDateDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCalendarSelectionSingleDateDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCalendarSelectionSingleDateDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCalendarSelectionSingleDateDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiCalendarSelectionSingleDateDelegate {
    /// An object that conforms to `UIKit.UICalendarSelectionSingleDateDelegate` by `value`'s impl of `UiCalendarSelectionSingleDateDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiCalendarSelectionSingleDateDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiCalendarSelectionSingleDateDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UICalendarSelectionSingleDateDelegate`, which a type conforms to through an adapter: `AnyUiCalendarSelectionSingleDateDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UICalendarSelectionSingleDateDelegate")
)]
pub trait UiCalendarSelectionSingleDateDelegate: Sized + 'static {
    /// `UIKit.UICalendarSelectionSingleDateDelegate.dateSelection(_:canSelectDate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dateSelection(_:canSelectDate:)")
    )]
    fn date_selection_can_select_date(
        &self,
        main: MainThread,
        selection: UiCalendarSelectionSingleDate,
        date_components: Option<DateComponents>,
    ) -> bool {
        let _ = (selection, date_components);
        main.never()
    }

    /// `UIKit.UICalendarSelectionSingleDateDelegate.dateSelection(_:didSelectDate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dateSelection(_:didSelectDate:)")
    )]
    fn date_selection_did_select_date(
        &self,
        main: MainThread,
        selection: UiCalendarSelectionSingleDate,
        date_components: Option<DateComponents>,
    );
}
