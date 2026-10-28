// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSharingCollaborationMode {
    /// `AppKit.NSSharingCollaborationMode.sendCopy`.
    pub const SEND_COPY: NsSharingCollaborationMode = NsSharingCollaborationMode(0);

    /// `AppKit.NSSharingCollaborationMode.collaborate`.
    pub const COLLABORATE: NsSharingCollaborationMode = NsSharingCollaborationMode(1);
}

/// `AppKit.NSSharingService`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSSharingService"))]
pub struct NsSharingService {
    pub(crate) absent: Absent,
}

impl Clone for NsSharingService {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSharingService {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSharingService`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSharingService> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSharingService) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSharingService {
    /// `AppKit.NSSharingService.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsSharingServiceDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingService.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsSharingServiceDelegate>) {
        let _ = value;
        match self.absent {}
    }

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
}

impl NsSharingService {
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
    rydshift_tool::apple(raw = "AppKit.NSSharingService.CloudKitOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSharingServiceCloudKitOptions(pub usize);

impl std::ops::BitOr for NsSharingServiceCloudKitOptions {
    type Output = NsSharingServiceCloudKitOptions;

    fn bitor(self, other: NsSharingServiceCloudKitOptions) -> NsSharingServiceCloudKitOptions {
        NsSharingServiceCloudKitOptions(self.0 | other.0)
    }
}

impl NsSharingServiceCloudKitOptions {
    /// `AppKit.NSSharingService.CloudKitOptions.standard`.
    pub const STANDARD: NsSharingServiceCloudKitOptions = NsSharingServiceCloudKitOptions(0);

    /// `AppKit.NSSharingService.CloudKitOptions.allowPublic`.
    pub const ALLOW_PUBLIC: NsSharingServiceCloudKitOptions = NsSharingServiceCloudKitOptions(1);

    /// `AppKit.NSSharingService.CloudKitOptions.allowPrivate`.
    pub const ALLOW_PRIVATE: NsSharingServiceCloudKitOptions = NsSharingServiceCloudKitOptions(2);

    /// `AppKit.NSSharingService.CloudKitOptions.allowReadOnly`.
    pub const ALLOW_READ_ONLY: NsSharingServiceCloudKitOptions =
        NsSharingServiceCloudKitOptions(16);

    /// `AppKit.NSSharingService.CloudKitOptions.allowReadWrite`.
    pub const ALLOW_READ_WRITE: NsSharingServiceCloudKitOptions =
        NsSharingServiceCloudKitOptions(32);
}
