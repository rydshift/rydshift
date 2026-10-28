// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSBundleResourceRequest`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSBundleResourceRequest",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct NsBundleResourceRequest {
    pub(crate) absent: Absent,
}

impl Clone for NsBundleResourceRequest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsBundleResourceRequest {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSBundleResourceRequest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsBundleResourceRequest> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsBundleResourceRequest) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsBundleResourceRequest {
    /// `Foundation.NSBundleResourceRequest.loadingPriority`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "loadingPriority",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn loading_priority(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.NSBundleResourceRequest.loadingPriority`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "loadingPriority",
            set,
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn set_loading_priority(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSBundleResourceRequest.bundle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "bundle", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn bundle(&self) -> Bundle {
        match self.absent {}
    }

    /// `Foundation.NSBundleResourceRequest.conditionallyBeginAccessingResources(completionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "conditionallyBeginAccessingResources(completionHandler:)",
            available = "iOS 18.0, macCatalyst 18.0",
            callback = "hopped"
        )
    )]
    pub fn conditionally_begin_accessing_resources(
        &self,
        completion_handler: Box<dyn FnMut(bool)>,
    ) {
        let _ = completion_handler;
        match self.absent {}
    }

    /// `Foundation.NSBundleResourceRequest.endAccessingResources()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "endAccessingResources()",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn end_accessing_resources(&self) {
        match self.absent {}
    }

    /// `Foundation.NSBundleResourceRequest.progress`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "progress", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn progress(&self) -> Progress {
        match self.absent {}
    }
}

/// `Foundation.NSCalendar`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSCalendar"))]
pub struct NsCalendar {
    pub(crate) absent: Absent,
}

impl Clone for NsCalendar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCalendar {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSCalendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCalendar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCalendar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCalendar {
    /// `Foundation.NSCalendar.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> Calendar {
        platform.never()
    }

    /// `Foundation.NSCalendar.autoupdatingCurrent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoupdatingCurrent")
    )]
    pub fn autoupdating_current(platform: Platform) -> Calendar {
        platform.never()
    }

    /// `Foundation.NSCalendar.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        platform: Platform,
        calendar_identifier_constant: &NsCalendarIdentifier,
    ) -> Option<NsCalendar> {
        let _ = calendar_identifier_constant;
        platform.never()
    }

    /// `Foundation.NSCalendar.init(calendarIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(calendarIdentifier:)"))]
    pub fn with_calendar_identifier(
        platform: Platform,
        ident: &NsCalendarIdentifier,
    ) -> Option<NsCalendar> {
        let _ = ident;
        platform.never()
    }

    /// `Foundation.NSCalendar.calendarIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendarIdentifier"))]
    pub fn calendar_identifier(&self) -> NsCalendarIdentifier {
        match self.absent {}
    }

    /// `Foundation.NSCalendar.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.NSCalendar.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> TimeZone {
        match self.absent {}
    }

    /// Sets `Foundation.NSCalendar.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone", set))]
    pub fn set_time_zone(&self, value: &TimeZone) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSCalendar.firstWeekday`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstWeekday"))]
    pub fn first_weekday(&self) -> isize {
        match self.absent {}
    }
}
