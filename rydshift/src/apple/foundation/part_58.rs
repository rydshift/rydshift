// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Dimension {
    /// `Foundation.Dimension.init(forLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forLocale:)"))]
    pub fn with_for_locale(platform: Platform, for_locale: &Locale) -> Dimension {
        let _ = for_locale;
        platform.never()
    }

    /// `Foundation.Dimension.converter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "converter"))]
    pub fn converter(&self) -> UnitConverter {
        match self.absent {}
    }

    /// `Foundation.Dimension.init(symbol:converter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:converter:)"))]
    pub fn with_symbol_converter(
        platform: Platform,
        symbol: &str,
        converter: &UnitConverter,
    ) -> Dimension {
        let _ = (symbol, converter);
        platform.never()
    }

    /// `Foundation.Dimension.baseUnit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "baseUnit()"))]
    pub fn base_unit(platform: Platform) -> Dimension {
        platform.never()
    }

    /// `Foundation.Dimension.init(symbol:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(symbol:)"))]
    pub fn with_symbol(platform: Platform, symbol: &str) -> Dimension {
        let _ = symbol;
        platform.never()
    }

    /// `Foundation.Dimension.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<Dimension> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.Dimension.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Dimension {
        platform.never()
    }
}

/// `Foundation.DistributedNotificationCenter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.DistributedNotificationCenter",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct DistributedNotificationCenter {
    pub(crate) absent: Absent,
}

impl Clone for DistributedNotificationCenter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DistributedNotificationCenter {
    /// The value as a `Foundation.NotificationCenter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_notification_center(&self) -> NotificationCenter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.DistributedNotificationCenter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<DistributedNotificationCenter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &DistributedNotificationCenter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl DistributedNotificationCenter {
    /// `Foundation.DistributedNotificationCenter.forType(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "forType(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn for_type(
        platform: Platform,
        notification_center_type: &DistributedNotificationCenterCenterType,
    ) -> DistributedNotificationCenter {
        let _ = notification_center_type;
        platform.never()
    }

    /// `Foundation.DistributedNotificationCenter.default()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "default()",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn default(platform: Platform) -> DistributedNotificationCenter {
        platform.never()
    }

    /// `Foundation.DistributedNotificationCenter.suspended`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "suspended", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn suspended(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.DistributedNotificationCenter.suspended`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "suspended",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_suspended(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.DistributedNotificationCenter.post(name:object:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "post(name:object:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn post(&self, a_name: &NsNotificationName, an_object: Option<&str>) {
        let _ = (a_name, an_object);
        match self.absent {}
    }

    /// `Foundation.DistributedNotificationCenter.removeObserver(_:name:object:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "removeObserver(_:name:object:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn remove_observer(
        &self,
        observer: &NsObject,
        a_name: Option<&NsNotificationName>,
        an_object: Option<&str>,
    ) {
        let _ = (observer, a_name, an_object);
        match self.absent {}
    }

    /// `Foundation.DistributedNotificationCenter.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> DistributedNotificationCenter {
        platform.never()
    }
}

/// `Foundation.DistributedNotificationCenter.CenterType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "Foundation.DistributedNotificationCenter.CenterType",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct DistributedNotificationCenterCenterType {
    pub(crate) absent: Absent,
}

impl Clone for DistributedNotificationCenterCenterType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
