// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.NumberFormatter.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NumberFormatter.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NumberFormatterStyle(pub usize);

impl NumberFormatterStyle {
    /// `Foundation.NumberFormatter.Style.none`.
    pub const NONE: NumberFormatterStyle = NumberFormatterStyle(0);

    /// `Foundation.NumberFormatter.Style.decimal`.
    pub const DECIMAL: NumberFormatterStyle = NumberFormatterStyle(1);

    /// `Foundation.NumberFormatter.Style.currency`.
    pub const CURRENCY: NumberFormatterStyle = NumberFormatterStyle(2);

    /// `Foundation.NumberFormatter.Style.percent`.
    pub const PERCENT: NumberFormatterStyle = NumberFormatterStyle(3);

    /// `Foundation.NumberFormatter.Style.scientific`.
    pub const SCIENTIFIC: NumberFormatterStyle = NumberFormatterStyle(4);

    /// `Foundation.NumberFormatter.Style.spellOut`.
    pub const SPELL_OUT: NumberFormatterStyle = NumberFormatterStyle(5);

    /// `Foundation.NumberFormatter.Style.ordinal`.
    pub const ORDINAL: NumberFormatterStyle = NumberFormatterStyle(6);

    /// `Foundation.NumberFormatter.Style.currencyISOCode`.
    pub const CURRENCY_ISO_CODE: NumberFormatterStyle = NumberFormatterStyle(8);

    /// `Foundation.NumberFormatter.Style.currencyPlural`.
    pub const CURRENCY_PLURAL: NumberFormatterStyle = NumberFormatterStyle(9);

    /// `Foundation.NumberFormatter.Style.currencyAccounting`.
    pub const CURRENCY_ACCOUNTING: NumberFormatterStyle = NumberFormatterStyle(10);
}

/// `Foundation.OperatingSystemVersion`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(record = "Foundation.OperatingSystemVersion")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OperatingSystemVersion {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "majorVersion"))]
    pub major_version: isize,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "minorVersion"))]
    pub minor_version: isize,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "patchVersion"))]
    pub patch_version: isize,
}

impl OperatingSystemVersion {
    /// `Foundation.OperatingSystemVersion.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> OperatingSystemVersion {
        platform.never()
    }

    /// `Foundation.OperatingSystemVersion.init(majorVersion:minorVersion:patchVersion:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(majorVersion:minorVersion:patchVersion:)")
    )]
    pub fn with_major_version_minor_version_patch_version(
        platform: Platform,
        major_version: isize,
        minor_version: isize,
        patch_version: isize,
    ) -> OperatingSystemVersion {
        let _ = (major_version, minor_version, patch_version);
        platform.never()
    }
}
