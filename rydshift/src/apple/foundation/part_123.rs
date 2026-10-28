// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCloseCommand {
    /// `Foundation.NSCloseCommand.init(commandDescription:)`.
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
    ) -> NsCloseCommand {
        let _ = command_def;
        platform.never()
    }

    /// `Foundation.NSCloseCommand.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsCloseCommand> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSCloseCommand.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsCloseCommand {
        platform.never()
    }
}

/// `Foundation.NSCoder`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSCoder"))]
pub struct NsCoder {
    pub(crate) absent: Absent,
}

impl Clone for NsCoder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCoder {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSCoder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCoder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCoder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCoder {
    /// `Foundation.NSCoder.encode(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn encode_cg_point(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodePoint()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodePoint()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn decode_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn encode_cg_size(&self, size: CgSize) {
        let _ = size;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeSize()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeSize()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn decode_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn encode_cg_rect(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeRect()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decodeRect()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn decode_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "encode(_:forKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn encode_for_key_cg_point(&self, point: CgPoint, key: &str) {
        let _ = (point, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "encode(_:forKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn encode_for_key_cg_size(&self, size: CgSize, key: &str) {
        let _ = (size, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "encode(_:forKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn encode_for_key_cg_rect(&self, rect: CgRect, key: &str) {
        let _ = (rect, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodePoint(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "decodePoint(forKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn decode_point_for_key(&self, key: &str) -> CgPoint {
        let _ = key;
        match self.absent {}
    }
}
