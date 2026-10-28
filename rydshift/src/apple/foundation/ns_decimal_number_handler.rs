// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSDecimalNumberHandler`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSDecimalNumberHandler")
)]
pub struct NsDecimalNumberHandler {
    pub(crate) absent: Absent,
}

impl Clone for NsDecimalNumberHandler {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDecimalNumberHandler {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSDecimalNumberHandler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDecimalNumberHandler> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDecimalNumberHandler) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDecimalNumberHandler {
    /// `Foundation.NSDecimalNumberHandler.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> NsDecimalNumberHandler {
        platform.never()
    }

    /// `Foundation.NSDecimalNumberHandler.init(roundingMode:scale:raiseOnExactness:raiseOnOverflow:raiseOnUnderflow:raiseOnDivideByZero:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(roundingMode:scale:raiseOnExactness:raiseOnOverflow:raiseOnUnderflow:raiseOnDivideByZero:)"
        )
    )]
    pub fn with_rounding_mode_scale_raise_on_exactness_raise_on_overflow_raise_on_underflow_raise_on_divide_by_zero(
        platform: Platform,
        rounding_mode: NsDecimalNumberRoundingMode,
        scale: i16,
        exact: bool,
        overflow: bool,
        underflow: bool,
        divide_by_zero: bool,
    ) -> NsDecimalNumberHandler {
        let _ = (
            rounding_mode,
            scale,
            exact,
            overflow,
            underflow,
            divide_by_zero,
        );
        platform.never()
    }

    /// `Foundation.NSDecimalNumberHandler.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsDecimalNumberHandler> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSDecimalNumberHandler.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDecimalNumberHandler {
        platform.never()
    }

    /// `Foundation.NSDecimalNumberHandler.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumberHandler.roundingMode()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "roundingMode()"))]
    pub fn rounding_mode(&self) -> NsDecimalNumberRoundingMode {
        match self.absent {}
    }

    /// `Foundation.NSDecimalNumberHandler.scale()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scale()"))]
    pub fn scale(&self) -> i16 {
        match self.absent {}
    }
}

/// `Foundation.NSDecimalNumber.RoundingMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSDecimalNumber.RoundingMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDecimalNumberRoundingMode(pub usize);

impl NsDecimalNumberRoundingMode {
    /// `Foundation.NSDecimalNumber.RoundingMode.plain`.
    pub const PLAIN: NsDecimalNumberRoundingMode = NsDecimalNumberRoundingMode(0);

    /// `Foundation.NSDecimalNumber.RoundingMode.down`.
    pub const DOWN: NsDecimalNumberRoundingMode = NsDecimalNumberRoundingMode(1);

    /// `Foundation.NSDecimalNumber.RoundingMode.up`.
    pub const UP: NsDecimalNumberRoundingMode = NsDecimalNumberRoundingMode(2);

    /// `Foundation.NSDecimalNumber.RoundingMode.bankers`.
    pub const BANKERS: NsDecimalNumberRoundingMode = NsDecimalNumberRoundingMode(3);
}

/// `Foundation.NSDeleteCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSDeleteCommand",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsDeleteCommand {
    pub(crate) absent: Absent,
}

impl Clone for NsDeleteCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDeleteCommand {
    /// The value as a `Foundation.NSScriptCommand`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_command(&self) -> NsScriptCommand {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSDeleteCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDeleteCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDeleteCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDeleteCommand {
    /// `Foundation.NSDeleteCommand.setReceiversSpecifier(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setReceiversSpecifier(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_receivers_specifier(&self, receivers_ref: Option<&NsScriptObjectSpecifier>) {
        let _ = receivers_ref;
        match self.absent {}
    }

    /// `Foundation.NSDeleteCommand.keySpecifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "keySpecifier",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn key_specifier(&self) -> NsScriptObjectSpecifier {
        match self.absent {}
    }

    /// `Foundation.NSDeleteCommand.init(commandDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(commandDescription:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_command_description(
        platform: Platform,
        command_def: &NsScriptCommandDescription,
    ) -> NsDeleteCommand {
        let _ = command_def;
        platform.never()
    }

    /// `Foundation.NSDeleteCommand.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsDeleteCommand> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSDeleteCommand.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsDeleteCommand {
        platform.never()
    }
}
