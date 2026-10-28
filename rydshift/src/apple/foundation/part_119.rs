// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCalendarIdentifier {
    /// `Foundation.NSCalendar.Identifier.kannada`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "kannada",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn kannada(platform: Platform, since: Since26_0) -> NsCalendarIdentifier {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.malayalam`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "malayalam",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn malayalam(platform: Platform, since: Since26_0) -> NsCalendarIdentifier {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.marathi`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "marathi",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn marathi(platform: Platform, since: Since26_0) -> NsCalendarIdentifier {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.odia`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "odia",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn odia(platform: Platform, since: Since26_0) -> NsCalendarIdentifier {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.tamil`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "tamil",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn tamil(platform: Platform, since: Since26_0) -> NsCalendarIdentifier {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.telugu`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "telugu",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn telugu(platform: Platform, since: Since26_0) -> NsCalendarIdentifier {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.vikram`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "vikram",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn vikram(platform: Platform, since: Since26_0) -> NsCalendarIdentifier {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.dangi`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "dangi",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn dangi(platform: Platform, since: Since26_0) -> NsCalendarIdentifier {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSCalendar.Identifier.vietnamese`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "vietnamese",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn vietnamese(platform: Platform, since: Since26_0) -> NsCalendarIdentifier {
        let _ = since;
        platform.never()
    }
}

/// `Foundation.NSCalendar.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSCalendar.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCalendarOptions(pub usize);

impl NsCalendarOptions {
    /// `Foundation.NSCalendar.Options.wrapComponents`.
    pub const WRAP_COMPONENTS: NsCalendarOptions = NsCalendarOptions(1);

    /// `Foundation.NSCalendar.Options.matchStrictly`.
    pub const MATCH_STRICTLY: NsCalendarOptions = NsCalendarOptions(2);

    /// `Foundation.NSCalendar.Options.searchBackwards`.
    pub const SEARCH_BACKWARDS: NsCalendarOptions = NsCalendarOptions(4);

    /// `Foundation.NSCalendar.Options.matchPreviousTimePreservingSmallerUnits`.
    pub const MATCH_PREVIOUS_TIME_PRESERVING_SMALLER_UNITS: NsCalendarOptions =
        NsCalendarOptions(256);

    /// `Foundation.NSCalendar.Options.matchNextTimePreservingSmallerUnits`.
    pub const MATCH_NEXT_TIME_PRESERVING_SMALLER_UNITS: NsCalendarOptions = NsCalendarOptions(512);

    /// `Foundation.NSCalendar.Options.matchNextTime`.
    pub const MATCH_NEXT_TIME: NsCalendarOptions = NsCalendarOptions(1024);

    /// `Foundation.NSCalendar.Options.matchFirst`.
    pub const MATCH_FIRST: NsCalendarOptions = NsCalendarOptions(4096);

    /// `Foundation.NSCalendar.Options.matchLast`.
    pub const MATCH_LAST: NsCalendarOptions = NsCalendarOptions(8192);
}

impl std::ops::BitOr for NsCalendarOptions {
    type Output = NsCalendarOptions;

    fn bitor(self, other: NsCalendarOptions) -> NsCalendarOptions {
        NsCalendarOptions(self.0 | other.0)
    }
}
