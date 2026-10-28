// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.thousandSeparator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "thousandSeparator", set, available = "macOS 15.0")
    )]
    pub fn set_thousand_separator(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.localizesFormat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizesFormat", available = "macOS 15.0")
    )]
    pub fn localizes_format(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.localizesFormat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizesFormat", set, available = "macOS 15.0")
    )]
    pub fn set_localizes_format(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.format`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "format", available = "macOS 15.0")
    )]
    pub fn format(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.format`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "format", set, available = "macOS 15.0")
    )]
    pub fn set_format(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.attributedStringForZero`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedStringForZero", available = "macOS 15.0")
    )]
    pub fn attributed_string_for_zero(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.attributedStringForZero`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedStringForZero", set, available = "macOS 15.0")
    )]
    pub fn set_attributed_string_for_zero(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.attributedStringForNil`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedStringForNil", available = "macOS 15.0")
    )]
    pub fn attributed_string_for_nil(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.attributedStringForNil`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedStringForNil", set, available = "macOS 15.0")
    )]
    pub fn set_attributed_string_for_nil(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.attributedStringForNotANumber`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedStringForNotANumber", available = "macOS 15.0")
    )]
    pub fn attributed_string_for_not_a_number(&self) -> NsAttributedString {
        match self.absent {}
    }
}

impl NumberFormatter {
    /// Sets `Foundation.NumberFormatter.attributedStringForNotANumber`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "attributedStringForNotANumber",
            set,
            available = "macOS 15.0"
        )
    )]
    pub fn set_attributed_string_for_not_a_number(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.roundingBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "roundingBehavior", available = "macOS 15.0")
    )]
    pub fn rounding_behavior(&self) -> NsDecimalNumberHandler {
        match self.absent {}
    }

    /// Sets `Foundation.NumberFormatter.roundingBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "roundingBehavior", set, available = "macOS 15.0")
    )]
    pub fn set_rounding_behavior(&self, value: &NsDecimalNumberHandler) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NumberFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NumberFormatter> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NumberFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NumberFormatter {
        platform.never()
    }
}

/// `Foundation.NumberFormatter.Behavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NumberFormatter.Behavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NumberFormatterBehavior(pub usize);

impl NumberFormatterBehavior {
    /// `Foundation.NumberFormatter.Behavior.default`.
    pub const DEFAULT: NumberFormatterBehavior = NumberFormatterBehavior(0);

    /// `Foundation.NumberFormatter.Behavior.behavior10_0`.
    pub const BEHAVIOR_10_0: NumberFormatterBehavior = NumberFormatterBehavior(1000);

    /// `Foundation.NumberFormatter.Behavior.behavior10_4`.
    pub const BEHAVIOR_10_4: NumberFormatterBehavior = NumberFormatterBehavior(1040);
}

/// `Foundation.NumberFormatter.PadPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NumberFormatter.PadPosition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NumberFormatterPadPosition(pub usize);

impl NumberFormatterPadPosition {
    /// `Foundation.NumberFormatter.PadPosition.beforePrefix`.
    pub const BEFORE_PREFIX: NumberFormatterPadPosition = NumberFormatterPadPosition(0);

    /// `Foundation.NumberFormatter.PadPosition.afterPrefix`.
    pub const AFTER_PREFIX: NumberFormatterPadPosition = NumberFormatterPadPosition(1);

    /// `Foundation.NumberFormatter.PadPosition.beforeSuffix`.
    pub const BEFORE_SUFFIX: NumberFormatterPadPosition = NumberFormatterPadPosition(2);

    /// `Foundation.NumberFormatter.PadPosition.afterSuffix`.
    pub const AFTER_SUFFIX: NumberFormatterPadPosition = NumberFormatterPadPosition(3);
}

/// `Foundation.NumberFormatter.RoundingMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NumberFormatter.RoundingMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NumberFormatterRoundingMode(pub usize);

impl NumberFormatterRoundingMode {
    /// `Foundation.NumberFormatter.RoundingMode.ceiling`.
    pub const CEILING: NumberFormatterRoundingMode = NumberFormatterRoundingMode(0);

    /// `Foundation.NumberFormatter.RoundingMode.floor`.
    pub const FLOOR: NumberFormatterRoundingMode = NumberFormatterRoundingMode(1);

    /// `Foundation.NumberFormatter.RoundingMode.down`.
    pub const DOWN: NumberFormatterRoundingMode = NumberFormatterRoundingMode(2);

    /// `Foundation.NumberFormatter.RoundingMode.up`.
    pub const UP: NumberFormatterRoundingMode = NumberFormatterRoundingMode(3);

    /// `Foundation.NumberFormatter.RoundingMode.halfEven`.
    pub const HALF_EVEN: NumberFormatterRoundingMode = NumberFormatterRoundingMode(4);

    /// `Foundation.NumberFormatter.RoundingMode.halfDown`.
    pub const HALF_DOWN: NumberFormatterRoundingMode = NumberFormatterRoundingMode(5);

    /// `Foundation.NumberFormatter.RoundingMode.halfUp`.
    pub const HALF_UP: NumberFormatterRoundingMode = NumberFormatterRoundingMode(6);
}
