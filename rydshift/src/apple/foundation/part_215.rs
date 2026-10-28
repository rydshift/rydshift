// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextCheckingKey {
    /// `Foundation.NSTextCheckingKey.phone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "phone"))]
    pub fn phone(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.airline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "airline"))]
    pub fn airline(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.flight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "flight"))]
    pub fn flight(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }
}

/// `Foundation.NSTextCheckingResult`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSTextCheckingResult")
)]
pub struct NsTextCheckingResult {
    pub(crate) absent: Absent,
}

impl Clone for NsTextCheckingResult {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextCheckingResult {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSTextCheckingResult`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextCheckingResult> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextCheckingResult) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextCheckingResult {
    /// `Foundation.NSTextCheckingResult.resultType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resultType"))]
    pub fn result_type(&self) -> NsTextCheckingResultCheckingType {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.range`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "range"))]
    pub fn range(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextCheckingResult> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.orthography`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orthography"))]
    pub fn orthography(&self) -> Option<NsOrthography> {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "date"))]
    pub fn date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.replacementString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "replacementString"))]
    pub fn replacement_string(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.alternativeStrings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternativeStrings"))]
    pub fn alternative_strings(&self) -> Option<Vec<String>> {
        match self.absent {}
    }
}

impl NsTextCheckingResult {
    /// `Foundation.NSTextCheckingResult.regularExpression`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "regularExpression"))]
    pub fn regular_expression(&self) -> Option<NsRegularExpression> {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.phoneNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phoneNumber"))]
    pub fn phone_number(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.numberOfRanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfRanges"))]
    pub fn number_of_ranges(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.range(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "range(at:)"))]
    pub fn range_at(&self, idx: isize) -> NsRange {
        let _ = idx;
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.range(withName:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "range(withName:)"))]
    pub fn range_with_name(&self, name: &str) -> NsRange {
        let _ = name;
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.adjustingRanges(offset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "adjustingRanges(offset:)"))]
    pub fn adjusting_ranges(&self, offset: isize) -> NsTextCheckingResult {
        let _ = offset;
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.orthographyCheckingResult(range:orthography:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "orthographyCheckingResult(range:orthography:)")
    )]
    pub fn orthography_checking_result(
        platform: Platform,
        range: NsRange,
        orthography: &NsOrthography,
    ) -> NsTextCheckingResult {
        let _ = (range, orthography);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.spellCheckingResult(range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "spellCheckingResult(range:)")
    )]
    pub fn spell_checking_result(platform: Platform, range: NsRange) -> NsTextCheckingResult {
        let _ = range;
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.dateCheckingResult(range:date:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "dateCheckingResult(range:date:)")
    )]
    pub fn date_checking_result_range_date(
        platform: Platform,
        range: NsRange,
        date: &Date,
    ) -> NsTextCheckingResult {
        let _ = (range, date);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.dateCheckingResult(range:date:timeZone:duration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "dateCheckingResult(range:date:timeZone:duration:)")
    )]
    pub fn date_checking_result_range_date_time_zone_duration(
        platform: Platform,
        range: NsRange,
        date: &Date,
        time_zone: &TimeZone,
        duration: f64,
    ) -> NsTextCheckingResult {
        let _ = (range, date, time_zone, duration);
        platform.never()
    }
}
