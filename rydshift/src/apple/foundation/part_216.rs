// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyNsSpellServerDelegate {
    /// An object that conforms to `Foundation.NSSpellServerDelegate` by `value`'s impl of `NsSpellServerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsSpellServerDelegate>(main: MainThread, value: T) -> AnyNsSpellServerDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.NSSpellServerDelegate`, which a type conforms to through an adapter: `AnyNsSpellServerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.NSSpellServerDelegate")
)]
pub trait NsSpellServerDelegate: Sized + 'static {}

/// `Foundation.NSString`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSString"))]
pub struct NsString {
    pub(crate) absent: Absent,
}

impl Clone for NsString {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsString {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsString> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsString) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsString {
    /// `Foundation.NSString.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string_ns_string(platform: Platform, a_string: &NsString) -> NsString {
        let _ = a_string;
        platform.never()
    }

    /// `Foundation.NSString.variantFittingPresentationWidth(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "variantFittingPresentationWidth(_:)")
    )]
    pub fn variant_fitting_presentation_width(&self, width: isize) -> String {
        let _ = width;
        match self.absent {}
    }

    /// `Foundation.NSString.addingPercentEncoding(withAllowedCharacters:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addingPercentEncoding(withAllowedCharacters:)")
    )]
    pub fn adding_percent_encoding(&self, allowed_characters: &CharacterSet) -> Option<String> {
        let _ = allowed_characters;
        match self.absent {}
    }

    /// `Foundation.NSString.removingPercentEncoding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "removingPercentEncoding"))]
    pub fn removing_percent_encoding(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSString.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSString.character(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "character(at:)"))]
    pub fn character(&self, index: isize) -> u16 {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.NSString.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsString {
        platform.never()
    }

    /// `Foundation.NSString.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsString> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSString.substring(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substring(from:)"))]
    pub fn substring_from(&self, from: isize) -> String {
        let _ = from;
        match self.absent {}
    }

    /// `Foundation.NSString.substring(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substring(to:)"))]
    pub fn substring_to(&self, to: isize) -> String {
        let _ = to;
        match self.absent {}
    }
}

impl NsString {
    /// `Foundation.NSString.substring(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substring(with:)"))]
    pub fn substring_with(&self, range: NsRange) -> String {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSString.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, string: &str) -> ComparisonResult {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.NSString.compare(_:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:options:)"))]
    pub fn compare_options(&self, string: &str, mask: NsStringCompareOptions) -> ComparisonResult {
        let _ = (string, mask);
        match self.absent {}
    }

    /// `Foundation.NSString.compare(_:options:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:options:range:)"))]
    pub fn compare_options_range(
        &self,
        string: &str,
        mask: NsStringCompareOptions,
        range_of_receiver_to_compare: NsRange,
    ) -> ComparisonResult {
        let _ = (string, mask, range_of_receiver_to_compare);
        match self.absent {}
    }

    /// `Foundation.NSString.compare(_:options:range:locale:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "compare(_:options:range:locale:)")
    )]
    pub fn compare_options_range_locale(
        &self,
        string: &str,
        mask: NsStringCompareOptions,
        range_of_receiver_to_compare: NsRange,
        locale: Option<&NsObject>,
    ) -> ComparisonResult {
        let _ = (string, mask, range_of_receiver_to_compare, locale);
        match self.absent {}
    }

    /// `Foundation.NSString.caseInsensitiveCompare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "caseInsensitiveCompare(_:)"))]
    pub fn case_insensitive_compare(&self, string: &str) -> ComparisonResult {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.NSString.localizedCompare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "localizedCompare(_:)"))]
    pub fn localized_compare(&self, string: &str) -> ComparisonResult {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.NSString.localizedCaseInsensitiveCompare(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedCaseInsensitiveCompare(_:)")
    )]
    pub fn localized_case_insensitive_compare(&self, string: &str) -> ComparisonResult {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.NSString.localizedStandardCompare(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedStandardCompare(_:)")
    )]
    pub fn localized_standard_compare(&self, string: &str) -> ComparisonResult {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.NSString.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, a_string: &str) -> bool {
        let _ = a_string;
        match self.absent {}
    }
}
