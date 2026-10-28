// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSSharingServiceDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSSharingServiceDelegate")
)]
pub struct AnyNsSharingServiceDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSharingServiceDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSharingServiceDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSharingServiceDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsSharingServiceDelegate {
    /// An object that conforms to `AppKit.NSSharingServiceDelegate` by `value`'s impl of `NsSharingServiceDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsSharingServiceDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsSharingServiceDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSSharingServiceDelegate`, which a type conforms to through an adapter: `AnyNsSharingServiceDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSSharingServiceDelegate")
)]
pub trait NsSharingServiceDelegate: Sized + 'static {}

/// `AppKit.NSSharingService.Name`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSSharingService.Name")
)]
pub struct NsSharingServiceName {
    pub(crate) absent: Absent,
}

impl Clone for NsSharingServiceName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSharingServiceName {
    /// `AppKit.NSSharingService.Name.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsSharingServiceName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSSharingService.Name.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsSharingServiceName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSSharingService.Name.composeEmail`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "composeEmail"))]
    pub fn compose_email(platform: Platform) -> NsSharingServiceName {
        platform.never()
    }

    /// `AppKit.NSSharingService.Name.composeMessage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "composeMessage"))]
    pub fn compose_message(platform: Platform) -> NsSharingServiceName {
        platform.never()
    }

    /// `AppKit.NSSharingService.Name.sendViaAirDrop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sendViaAirDrop"))]
    pub fn send_via_air_drop(platform: Platform) -> NsSharingServiceName {
        platform.never()
    }

    /// `AppKit.NSSharingService.Name.addToSafariReadingList`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "addToSafariReadingList")
    )]
    pub fn add_to_safari_reading_list(platform: Platform) -> NsSharingServiceName {
        platform.never()
    }

    /// `AppKit.NSSharingService.Name.addToIPhoto`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "addToIPhoto"))]
    pub fn add_to_i_photo(platform: Platform) -> NsSharingServiceName {
        platform.never()
    }

    /// `AppKit.NSSharingService.Name.addToAperture`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "addToAperture"))]
    pub fn add_to_aperture(platform: Platform) -> NsSharingServiceName {
        platform.never()
    }

    /// `AppKit.NSSharingService.Name.useAsDesktopPicture`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "useAsDesktopPicture")
    )]
    pub fn use_as_desktop_picture(platform: Platform) -> NsSharingServiceName {
        platform.never()
    }

    /// `AppKit.NSSharingService.Name.cloudSharing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cloudSharing"))]
    pub fn cloud_sharing(platform: Platform) -> NsSharingServiceName {
        platform.never()
    }
}

/// `AppKit.NSSharingServicePicker`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSharingServicePicker")
)]
pub struct NsSharingServicePicker {
    pub(crate) absent: Absent,
}

impl Clone for NsSharingServicePicker {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSharingServicePicker {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSharingServicePicker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSharingServicePicker> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSharingServicePicker) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSharingServicePicker {
    /// `AppKit.NSSharingServicePicker.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsSharingServicePickerDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingServicePicker.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsSharingServicePickerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePicker.init(items:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(items:)"))]
    pub fn with_items(platform: Platform, items: &[&NsObject]) -> NsSharingServicePicker {
        let _ = items;
        platform.never()
    }

    /// `AppKit.NSSharingServicePicker.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSharingServicePicker.standardShareMenuItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardShareMenuItem"))]
    pub fn standard_share_menu_item(&self) -> NsMenuItem {
        match self.absent {}
    }
}
