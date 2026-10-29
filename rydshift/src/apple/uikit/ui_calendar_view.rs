// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiCalendarView {
    /// `UIKit.UICalendarView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiCalendarViewDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiCalendarViewDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.selectionBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionBehavior"))]
    pub fn selection_behavior(&self) -> Option<UiCalendarSelection> {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.selectionBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionBehavior", set))]
    pub fn set_selection_behavior(&self, value: Option<&UiCalendarSelection>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Calendar {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&self, value: &Calendar) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&self, value: Option<&TimeZone>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiCalendarView {
    /// `UIKit.UICalendarView.fontDesign`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fontDesign"))]
    pub fn font_design(&self) -> UiFontDescriptorSystemDesign {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.fontDesign`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fontDesign", set))]
    pub fn set_font_design(&self, value: &UiFontDescriptorSystemDesign) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.availableDateRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availableDateRange"))]
    pub fn available_date_range(&self) -> DateInterval {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.availableDateRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availableDateRange", set))]
    pub fn set_available_date_range(&self, value: &DateInterval) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.visibleDateComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleDateComponents"))]
    pub fn visible_date_components(&self) -> DateComponents {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.visibleDateComponents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "visibleDateComponents", set)
    )]
    pub fn set_visible_date_components(&self, value: &DateComponents) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.setVisibleDateComponents(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setVisibleDateComponents(_:animated:)")
    )]
    pub fn set_visible_date_components_animated(
        &self,
        date_components: &DateComponents,
        animated: bool,
    ) {
        let _ = (date_components, animated);
        match self.absent {}
    }

    /// `UIKit.UICalendarView.wantsDateDecorations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsDateDecorations"))]
    pub fn wants_date_decorations(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.wantsDateDecorations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsDateDecorations", set))]
    pub fn set_wants_date_decorations(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.reloadDecorations(forDateComponents:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "reloadDecorations(forDateComponents:animated:)")
    )]
    pub fn reload_decorations(&self, dates: &[&DateComponents], animated: bool) {
        let _ = (dates, animated);
        match self.absent {}
    }
}

impl UiCalendarView {
    /// `UIKit.UICalendarView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiCalendarView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UICalendarView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCalendarView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICalendarView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCalendarView {
        main.never()
    }
}
