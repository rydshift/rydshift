// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsxpcListenerEndpoint {
    /// `Foundation.NSXPCListenerEndpoint.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsxpcListenerEndpoint> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSXPCListenerEndpoint.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsxpcListenerEndpoint {
        platform.never()
    }

    /// `Foundation.NSXPCListenerEndpoint.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSXPCListenerEndpoint.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `any Foundation.NSXPCProxyCreating`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSXPCProxyCreating")
)]
pub struct AnyNsxpcProxyCreating {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsxpcProxyCreating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsxpcProxyCreating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsxpcProxyCreating) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "Foundation.NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy"
    )
)]
pub struct NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy {
    pub(crate) absent: Absent,
}

impl Clone for NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy {
    /// `Foundation.NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(
        platform: Platform,
    ) -> NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy.always`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "always"))]
    pub fn always(
        platform: Platform,
    ) -> NumberFormatStyleConfigurationDecimalSeparatorDisplayStrategy {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.NumberFormatStyleConfiguration.Grouping`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NumberFormatStyleConfiguration.Grouping")
)]
pub struct NumberFormatStyleConfigurationGrouping {
    pub(crate) absent: Absent,
}

impl Clone for NumberFormatStyleConfigurationGrouping {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NumberFormatStyleConfigurationGrouping {
    /// `Foundation.NumberFormatStyleConfiguration.Grouping.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> NumberFormatStyleConfigurationGrouping {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Grouping.never`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "never"))]
    pub fn never_(platform: Platform) -> NumberFormatStyleConfigurationGrouping {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Grouping.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NumberFormatStyleConfiguration.Grouping.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.NumberFormatStyleConfiguration.Notation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NumberFormatStyleConfiguration.Notation")
)]
pub struct NumberFormatStyleConfigurationNotation {
    pub(crate) absent: Absent,
}

impl Clone for NumberFormatStyleConfigurationNotation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NumberFormatStyleConfigurationNotation {
    /// `Foundation.NumberFormatStyleConfiguration.Notation.scientific`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "scientific"))]
    pub fn scientific(platform: Platform) -> NumberFormatStyleConfigurationNotation {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Notation.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> NumberFormatStyleConfigurationNotation {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Notation.compactName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "compactName"))]
    pub fn compact_name(platform: Platform) -> NumberFormatStyleConfigurationNotation {
        platform.never()
    }

    /// `Foundation.NumberFormatStyleConfiguration.Notation.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NumberFormatStyleConfiguration.Notation.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.NumberFormatStyleConfiguration.Precision`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NumberFormatStyleConfiguration.Precision")
)]
pub struct NumberFormatStyleConfigurationPrecision {
    pub(crate) absent: Absent,
}

impl Clone for NumberFormatStyleConfigurationPrecision {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
