// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyNsTextContentStorageDelegate {
    /// An object that conforms to `AppKit.NSTextContentStorageDelegate` by `value`'s impl of `NsTextContentStorageDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTextContentStorageDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsTextContentStorageDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTextContentStorageDelegate`, which a type conforms to through an adapter: `AnyNsTextContentStorageDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSTextContentStorageDelegate")
)]
pub trait NsTextContentStorageDelegate: Sized + 'static {}

/// `AppKit.NSTextContentType`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSTextContentType"))]
pub struct NsTextContentType {
    pub(crate) absent: Absent,
}

impl Clone for NsTextContentType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextContentType {
    /// `AppKit.NSTextContentType.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsTextContentType {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSTextContentType.username`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "username"))]
    pub fn username(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.password`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "password"))]
    pub fn password(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.oneTimeCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "oneTimeCode"))]
    pub fn one_time_code(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.newPassword`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "newPassword"))]
    pub fn new_password(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.namePrefix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "namePrefix"))]
    pub fn name_prefix(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.givenName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "givenName"))]
    pub fn given_name(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.middleName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "middleName"))]
    pub fn middle_name(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.familyName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "familyName"))]
    pub fn family_name(platform: Platform) -> NsTextContentType {
        platform.never()
    }
}

impl NsTextContentType {
    /// `AppKit.NSTextContentType.nameSuffix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nameSuffix"))]
    pub fn name_suffix(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.nickname`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nickname"))]
    pub fn nickname(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.jobTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "jobTitle"))]
    pub fn job_title(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.organizationName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "organizationName"))]
    pub fn organization_name(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "location"))]
    pub fn location(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.fullStreetAddress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fullStreetAddress"))]
    pub fn full_street_address(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.streetAddressLine1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "streetAddressLine1"))]
    pub fn street_address_line1(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.streetAddressLine2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "streetAddressLine2"))]
    pub fn street_address_line2(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.addressCity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "addressCity"))]
    pub fn address_city(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.addressState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "addressState"))]
    pub fn address_state(platform: Platform) -> NsTextContentType {
        platform.never()
    }
}
