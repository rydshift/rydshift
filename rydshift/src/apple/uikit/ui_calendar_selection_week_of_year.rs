// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICalendarSelectionWeekOfYear`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICalendarSelectionWeekOfYear", main_actor)
)]
pub struct UiCalendarSelectionWeekOfYear {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCalendarSelectionWeekOfYear {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCalendarSelectionWeekOfYear {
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

    /// The value, where `object` is a `UIKit.UICalendarSelectionWeekOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCalendarSelectionWeekOfYear> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCalendarSelectionWeekOfYear) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCalendarSelectionWeekOfYear {
    /// `UIKit.UICalendarSelectionWeekOfYear.selectedWeekOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedWeekOfYear"))]
    pub fn selected_week_of_year(&self) -> Option<DateComponents> {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarSelectionWeekOfYear.selectedWeekOfYear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedWeekOfYear", set))]
    pub fn set_selected_week_of_year(&self, value: Option<&DateComponents>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarSelectionWeekOfYear.setSelected(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelected(_:animated:)"))]
    pub fn set_selected(&self, selected_week_of_year: Option<&DateComponents>, animated: bool) {
        let _ = (selected_week_of_year, animated);
        match self.absent {}
    }

    /// `UIKit.UICalendarSelectionWeekOfYear.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiCalendarSelectionWeekOfYearDelegate> {
        match self.absent {}
    }

    /// `UIKit.UICalendarSelectionWeekOfYear.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: Option<&AnyUiCalendarSelectionWeekOfYearDelegate>,
    ) -> UiCalendarSelectionWeekOfYear {
        let _ = delegate;
        main.never()
    }
}

/// `any UIKit.UICalendarSelectionWeekOfYearDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICalendarSelectionWeekOfYearDelegate", main_actor)
)]
pub struct AnyUiCalendarSelectionWeekOfYearDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCalendarSelectionWeekOfYearDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCalendarSelectionWeekOfYearDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCalendarSelectionWeekOfYearDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiCalendarSelectionWeekOfYearDelegate {
    /// An object that conforms to `UIKit.UICalendarSelectionWeekOfYearDelegate` by `value`'s impl of `UiCalendarSelectionWeekOfYearDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiCalendarSelectionWeekOfYearDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiCalendarSelectionWeekOfYearDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UICalendarSelectionWeekOfYearDelegate`, which a type conforms to through an adapter: `AnyUiCalendarSelectionWeekOfYearDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UICalendarSelectionWeekOfYearDelegate")
)]
pub trait UiCalendarSelectionWeekOfYearDelegate: Sized + 'static {
    /// `UIKit.UICalendarSelectionWeekOfYearDelegate.week(ofYearSelection:canSelectWeekOfYear:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "week(ofYearSelection:canSelectWeekOfYear:)")
    )]
    fn week_of_year_selection_can_select_week_of_year(
        &self,
        main: MainThread,
        selection: UiCalendarSelectionWeekOfYear,
        week_of_year_components: Option<DateComponents>,
    ) -> bool {
        let _ = (selection, week_of_year_components);
        main.never()
    }

    /// `UIKit.UICalendarSelectionWeekOfYearDelegate.week(ofYearSelection:didSelectWeekOfYear:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "week(ofYearSelection:didSelectWeekOfYear:)")
    )]
    fn week_of_year_selection_did_select_week_of_year(
        &self,
        main: MainThread,
        selection: UiCalendarSelectionWeekOfYear,
        week_of_year_components: Option<DateComponents>,
    );
}

/// `UIKit.UICalendarView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICalendarView", main_actor)
)]
pub struct UiCalendarView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCalendarView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCalendarView {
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

    /// The value, where `object` is a `UIKit.UICalendarView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCalendarView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCalendarView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
