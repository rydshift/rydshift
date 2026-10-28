// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSharingService {
    /// `AppKit.NSSharingService.permanentLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "permanentLink"))]
    pub fn permanent_link(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSSharingService.accountName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accountName"))]
    pub fn account_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSharingService.attachmentFileURLs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachmentFileURLs"))]
    pub fn attachment_file_ur_ls(&self) -> Option<Vec<Url>> {
        match self.absent {}
    }

    /// `AppKit.NSSharingService.init(named:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(named:)"))]
    pub fn with_named(
        platform: Platform,
        service_name: &NsSharingServiceName,
    ) -> Option<NsSharingService> {
        let _ = service_name;
        platform.never()
    }

    /// `AppKit.NSSharingService.canPerform(withItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canPerform(withItems:)"))]
    pub fn can_perform(&self, items: Option<&[&NsObject]>) -> bool {
        let _ = items;
        match self.absent {}
    }

    /// `AppKit.NSSharingService.perform(withItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "perform(withItems:)"))]
    pub fn perform(&self, items: &[&NsObject]) {
        let _ = items;
        match self.absent {}
    }
}

/// `AppKit.NSSharingService.CloudKitOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSSharingService.CloudKitOptions")
)]
pub struct NsSharingServiceCloudKitOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsSharingServiceCloudKitOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSharingServiceCloudKitOptions {
    /// `AppKit.NSSharingService.CloudKitOptions.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> NsSharingServiceCloudKitOptions {
        platform.never()
    }

    /// `AppKit.NSSharingService.CloudKitOptions.allowPublic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allowPublic"))]
    pub fn allow_public(platform: Platform) -> NsSharingServiceCloudKitOptions {
        platform.never()
    }

    /// `AppKit.NSSharingService.CloudKitOptions.allowPrivate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allowPrivate"))]
    pub fn allow_private(platform: Platform) -> NsSharingServiceCloudKitOptions {
        platform.never()
    }

    /// `AppKit.NSSharingService.CloudKitOptions.allowReadOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allowReadOnly"))]
    pub fn allow_read_only(platform: Platform) -> NsSharingServiceCloudKitOptions {
        platform.never()
    }

    /// `AppKit.NSSharingService.CloudKitOptions.allowReadWrite`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allowReadWrite"))]
    pub fn allow_read_write(platform: Platform) -> NsSharingServiceCloudKitOptions {
        platform.never()
    }
}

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
