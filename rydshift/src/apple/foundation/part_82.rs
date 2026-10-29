// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsurlRequestNetworkServiceType {
    /// `Foundation.NSURLRequest.NetworkServiceType.default`.
    pub const DEFAULT: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(0);

    /// `Foundation.NSURLRequest.NetworkServiceType.video`.
    pub const VIDEO: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(2);

    /// `Foundation.NSURLRequest.NetworkServiceType.background`.
    pub const BACKGROUND: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(3);

    /// `Foundation.NSURLRequest.NetworkServiceType.voice`.
    pub const VOICE: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(4);

    /// `Foundation.NSURLRequest.NetworkServiceType.responsiveData`.
    pub const RESPONSIVE_DATA: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(6);

    /// `Foundation.NSURLRequest.NetworkServiceType.avStreaming`.
    pub const AV_STREAMING: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(8);

    /// `Foundation.NSURLRequest.NetworkServiceType.responsiveAV`.
    pub const RESPONSIVE_AV: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(9);

    /// `Foundation.NSURLRequest.NetworkServiceType.callSignaling`.
    pub const CALL_SIGNALING: NsurlRequestNetworkServiceType = NsurlRequestNetworkServiceType(11);
}

/// `Foundation.NumberFormatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NumberFormatter"))]
pub struct NumberFormatter {
    pub(crate) absent: Absent,
}

impl Clone for NumberFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NumberFormatter {
    /// The value as a `Foundation.Formatter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_formatter(&self) -> Formatter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NumberFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NumberFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NumberFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NumberFormatter {
    /// `Foundation.NumberFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext"))]
    pub fn formatting_context(&self) -> FormatterContext {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext", set))]
    pub fn set_formatting_context(&self, value: FormatterContext) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.string(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:)"))]
    pub fn string(&self, number: &NsNumber) -> Option<String> {
        let _ = number;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.number(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "number(from:)"))]
    pub fn number(&self, string: &str) -> Option<NsNumber> {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.localizedString(from:number:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localizedString(from:number:)")
    )]
    pub fn localized_string(
        platform: Platform,
        num: &NsNumber,
        nstyle: NumberFormatterStyle,
    ) -> String {
        let _ = (num, nstyle);
        platform.never()
    }

    /// `Foundation.NumberFormatter.defaultFormatterBehavior()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "defaultFormatterBehavior()")
    )]
    pub fn default_formatter_behavior(platform: Platform) -> NumberFormatterBehavior {
        platform.never()
    }

    /// `Foundation.NumberFormatter.setDefaultFormatterBehavior(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "setDefaultFormatterBehavior(_:)")
    )]
    pub fn set_default_formatter_behavior(platform: Platform, behavior: NumberFormatterBehavior) {
        let _ = behavior;
        platform.never()
    }

    /// `Foundation.NumberFormatter.minimumGroupingDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumGroupingDigits"))]
    pub fn minimum_grouping_digits(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.minimumGroupingDigits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumGroupingDigits", set)
    )]
    pub fn set_minimum_grouping_digits(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.numberStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberStyle"))]
    pub fn number_style(&self) -> NumberFormatterStyle {
        match self.absent {}
    }
}

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.numberStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberStyle", set))]
    pub fn set_number_style(&self, value: NumberFormatterStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.generatesDecimalNumbers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "generatesDecimalNumbers"))]
    pub fn generates_decimal_numbers(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.generatesDecimalNumbers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "generatesDecimalNumbers", set)
    )]
    pub fn set_generates_decimal_numbers(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.formatterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatterBehavior"))]
    pub fn formatter_behavior(&self) -> NumberFormatterBehavior {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.formatterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatterBehavior", set))]
    pub fn set_formatter_behavior(&self, value: NumberFormatterBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.negativeFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "negativeFormat"))]
    pub fn negative_format(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.negativeFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "negativeFormat", set))]
    pub fn set_negative_format(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.positiveFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "positiveFormat"))]
    pub fn positive_format(&self) -> Option<String> {
        match self.absent {}
    }
}
