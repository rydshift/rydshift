// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAffineTransformStruct {
    /// `Foundation.NSAffineTransformStruct.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsAffineTransformStruct {
        platform.never()
    }

    /// `Foundation.NSAffineTransformStruct.init(m11:m12:m21:m22:tX:tY:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(m11:m12:m21:m22:tX:tY:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_m11_m12_m21_m22_t_x_t_y(
        platform: Platform,
        m_11: f64,
        m_12: f64,
        m_21: f64,
        m_22: f64,
        t_x: f64,
        t_y: f64,
    ) -> NsAffineTransformStruct {
        let _ = (m_11, m_12, m_21, m_22, t_x, t_y);
        platform.never()
    }
}

/// `Foundation.NSAppleEventDescriptor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSAppleEventDescriptor",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsAppleEventDescriptor {
    pub(crate) absent: Absent,
}

impl Clone for NsAppleEventDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAppleEventDescriptor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSAppleEventDescriptor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAppleEventDescriptor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAppleEventDescriptor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAppleEventDescriptor {
    /// `Foundation.NSAppleEventDescriptor.null()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "null()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn null(platform: Platform) -> NsAppleEventDescriptor {
        platform.never()
    }

    /// `Foundation.NSAppleEventDescriptor.init(boolean:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(boolean:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_boolean(platform: Platform, boolean: bool) -> NsAppleEventDescriptor {
        let _ = boolean;
        platform.never()
    }

    /// `Foundation.NSAppleEventDescriptor.init(int32:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(int32:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_int32(platform: Platform, signed_int: i32) -> NsAppleEventDescriptor {
        let _ = signed_int;
        platform.never()
    }

    /// `Foundation.NSAppleEventDescriptor.init(double:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(double:)", available = "macOS 15.0")
    )]
    pub fn with_double(platform: Platform, double_value: f64) -> NsAppleEventDescriptor {
        let _ = double_value;
        platform.never()
    }

    /// `Foundation.NSAppleEventDescriptor.init(string:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(string:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_string(platform: Platform, string: &str) -> NsAppleEventDescriptor {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSAppleEventDescriptor.init(date:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(date:)", available = "macOS 15.0")
    )]
    pub fn with_date(platform: Platform, date: &Date) -> NsAppleEventDescriptor {
        let _ = date;
        platform.never()
    }

    /// `Foundation.NSAppleEventDescriptor.init(fileURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(fileURL:)", available = "macOS 15.0")
    )]
    pub fn with_file_url(platform: Platform, file_url: &Url) -> NsAppleEventDescriptor {
        let _ = file_url;
        platform.never()
    }

    /// `Foundation.NSAppleEventDescriptor.list()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "list()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn list(platform: Platform) -> NsAppleEventDescriptor {
        platform.never()
    }

    /// `Foundation.NSAppleEventDescriptor.record()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "record()",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn record(platform: Platform) -> NsAppleEventDescriptor {
        platform.never()
    }

    /// `Foundation.NSAppleEventDescriptor.currentProcess()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "currentProcess()", available = "macOS 15.0")
    )]
    pub fn current_process(platform: Platform) -> NsAppleEventDescriptor {
        platform.never()
    }
}
