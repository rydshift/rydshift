// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
