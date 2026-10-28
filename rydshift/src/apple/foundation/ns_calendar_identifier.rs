// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSCalendar.Identifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSCalendar.Identifier")
)]
pub struct NsCalendarIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for NsCalendarIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCalendarIdentifier {
    /// `Foundation.NSCalendar.Identifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsCalendarIdentifier {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsCalendarIdentifier {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.gregorian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gregorian"))]
    pub fn gregorian(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.buddhist`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "buddhist"))]
    pub fn buddhist(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.chinese`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "chinese"))]
    pub fn chinese(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.coptic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "coptic"))]
    pub fn coptic(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.ethiopicAmeteMihret`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ethiopicAmeteMihret")
    )]
    pub fn ethiopic_amete_mihret(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.ethiopicAmeteAlem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ethiopicAmeteAlem"))]
    pub fn ethiopic_amete_alem(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.hebrew`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hebrew"))]
    pub fn hebrew(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.ISO8601`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ISO8601"))]
    pub fn iso8601(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }
}

impl NsCalendarIdentifier {
    /// `Foundation.NSCalendar.Identifier.indian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "indian"))]
    pub fn indian(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.islamic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "islamic"))]
    pub fn islamic(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.islamicCivil`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "islamicCivil"))]
    pub fn islamic_civil(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.japanese`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "japanese"))]
    pub fn japanese(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.persian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "persian"))]
    pub fn persian(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.republicOfChina`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "republicOfChina"))]
    pub fn republic_of_china(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.islamicTabular`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "islamicTabular"))]
    pub fn islamic_tabular(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.islamicUmmAlQura`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "islamicUmmAlQura"))]
    pub fn islamic_umm_al_qura(platform: Platform) -> NsCalendarIdentifier {
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.bangla`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "bangla",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn bangla(platform: Platform, since: Since26_0) -> NsCalendarIdentifier {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.gujarati`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "gujarati",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn gujarati(platform: Platform, since: Since26_0) -> NsCalendarIdentifier {
        let _ = since;
        platform.never()
    }
}
