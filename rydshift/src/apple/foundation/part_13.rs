// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ByteCountFormatStyleUnits {
    /// `Foundation.ByteCountFormatStyle.Units.bytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bytes"))]
    pub fn bytes(platform: Platform) -> ByteCountFormatStyleUnits {
        platform.never()
    }

    /// `Foundation.ByteCountFormatStyle.Units.kb`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kb"))]
    pub fn kb(platform: Platform) -> ByteCountFormatStyleUnits {
        platform.never()
    }

    /// `Foundation.ByteCountFormatStyle.Units.mb`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mb"))]
    pub fn mb(platform: Platform) -> ByteCountFormatStyleUnits {
        platform.never()
    }

    /// `Foundation.ByteCountFormatStyle.Units.gb`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gb"))]
    pub fn gb(platform: Platform) -> ByteCountFormatStyleUnits {
        platform.never()
    }

    /// `Foundation.ByteCountFormatStyle.Units.tb`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tb"))]
    pub fn tb(platform: Platform) -> ByteCountFormatStyleUnits {
        platform.never()
    }

    /// `Foundation.ByteCountFormatStyle.Units.pb`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pb"))]
    pub fn pb(platform: Platform) -> ByteCountFormatStyleUnits {
        platform.never()
    }

    /// `Foundation.ByteCountFormatStyle.Units.eb`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "eb"))]
    pub fn eb(platform: Platform) -> ByteCountFormatStyleUnits {
        platform.never()
    }

    /// `Foundation.ByteCountFormatStyle.Units.zb`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zb"))]
    pub fn zb(platform: Platform) -> ByteCountFormatStyleUnits {
        platform.never()
    }

    /// `Foundation.ByteCountFormatStyle.Units.ybOrHigher`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ybOrHigher"))]
    pub fn yb_or_higher(platform: Platform) -> ByteCountFormatStyleUnits {
        platform.never()
    }

    /// `Foundation.ByteCountFormatStyle.Units.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> ByteCountFormatStyleUnits {
        platform.never()
    }
}

impl ByteCountFormatStyleUnits {
    /// `Foundation.ByteCountFormatStyle.Units.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> ByteCountFormatStyleUnits {
        platform.never()
    }
}

/// `Foundation.ByteCountFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.ByteCountFormatter")
)]
pub struct ByteCountFormatter {
    pub(crate) absent: Absent,
}

impl Clone for ByteCountFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ByteCountFormatter {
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

    /// The value, where `object` is a `Foundation.ByteCountFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<ByteCountFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &ByteCountFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl ByteCountFormatter {
    /// `Foundation.ByteCountFormatter.string(fromByteCount:countStyle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "string(fromByteCount:countStyle:)")
    )]
    pub fn string_from_byte_count_count_style(
        platform: Platform,
        byte_count: i64,
        count_style: ByteCountFormatterCountStyle,
    ) -> String {
        let _ = (byte_count, count_style);
        platform.never()
    }

    /// `Foundation.ByteCountFormatter.string(fromByteCount:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(fromByteCount:)"))]
    pub fn string_from_byte_count(&self, byte_count: i64) -> String {
        let _ = byte_count;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatter.string(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(for:)"))]
    pub fn string_for(&self, obj: Option<&NsObject>) -> Option<String> {
        let _ = obj;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatter.allowedUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedUnits"))]
    pub fn allowed_units(&self) -> ByteCountFormatterUnits {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatter.allowedUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedUnits", set))]
    pub fn set_allowed_units(&self, value: ByteCountFormatterUnits) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatter.countStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "countStyle"))]
    pub fn count_style(&self) -> ByteCountFormatterCountStyle {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatter.countStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "countStyle", set))]
    pub fn set_count_style(&self, value: ByteCountFormatterCountStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatter.allowsNonnumericFormatting`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsNonnumericFormatting")
    )]
    pub fn allows_nonnumeric_formatting(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatter.allowsNonnumericFormatting`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsNonnumericFormatting", set)
    )]
    pub fn set_allows_nonnumeric_formatting(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatter.includesUnit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includesUnit"))]
    pub fn includes_unit(&self) -> bool {
        match self.absent {}
    }
}
