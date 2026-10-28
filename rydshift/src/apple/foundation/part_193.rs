// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsTextCheckingResult {
    /// `Foundation.NSTextCheckingResult.linkCheckingResult(range:url:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "linkCheckingResult(range:url:)")
    )]
    pub fn link_checking_result(
        platform: Platform,
        range: NsRange,
        url: &Url,
    ) -> NsTextCheckingResult {
        let _ = (range, url);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.quoteCheckingResult(range:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "quoteCheckingResult(range:replacementString:)")
    )]
    pub fn quote_checking_result(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.dashCheckingResult(range:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "dashCheckingResult(range:replacementString:)")
    )]
    pub fn dash_checking_result(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.replacementCheckingResult(range:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "replacementCheckingResult(range:replacementString:)"
        )
    )]
    pub fn replacement_checking_result(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.correctionCheckingResult(range:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "correctionCheckingResult(range:replacementString:)")
    )]
    pub fn correction_checking_result_range_replacement_string(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.correctionCheckingResult(range:replacementString:alternativeStrings:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "correctionCheckingResult(range:replacementString:alternativeStrings:)"
        )
    )]
    pub fn correction_checking_result_range_replacement_string_alternative_strings(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
        alternative_strings: &[&str],
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string, alternative_strings);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.phoneNumberCheckingResult(range:phoneNumber:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "phoneNumberCheckingResult(range:phoneNumber:)")
    )]
    pub fn phone_number_checking_result(
        platform: Platform,
        range: NsRange,
        phone_number: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, phone_number);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextCheckingResult {
        platform.never()
    }
}
