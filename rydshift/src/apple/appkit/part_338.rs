// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSharingService {
    /// `AppKit.NSSharingService.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSSharingService.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> NsImage {
        match self.absent {}
    }

    /// `AppKit.NSSharingService.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateImage"))]
    pub fn alternate_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// `AppKit.NSSharingService.menuItemTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuItemTitle"))]
    pub fn menu_item_title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingService.menuItemTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuItemTitle", set))]
    pub fn set_menu_item_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingService.recipients`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "recipients"))]
    pub fn recipients(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingService.recipients`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "recipients", set))]
    pub fn set_recipients(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingService.subject`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subject"))]
    pub fn subject(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingService.subject`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subject", set))]
    pub fn set_subject(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingService.messageBody`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "messageBody"))]
    pub fn message_body(&self) -> Option<String> {
        match self.absent {}
    }
}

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
