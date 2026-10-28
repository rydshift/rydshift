// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.URLCredentialStorage`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLCredentialStorage")
)]
pub struct UrlCredentialStorage {
    pub(crate) absent: Absent,
}

impl Clone for UrlCredentialStorage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlCredentialStorage {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLCredentialStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlCredentialStorage> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlCredentialStorage) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlCredentialStorage {
    /// `Foundation.URLCredentialStorage.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> UrlCredentialStorage {
        platform.never()
    }

    /// `Foundation.URLCredentialStorage.set(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:for:)"))]
    pub fn set_for(&self, credential: &UrlCredential, space: &UrlProtectionSpace) {
        let _ = (credential, space);
        match self.absent {}
    }

    /// `Foundation.URLCredentialStorage.remove(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:for:)"))]
    pub fn remove(&self, credential: &UrlCredential, space: &UrlProtectionSpace) {
        let _ = (credential, space);
        match self.absent {}
    }

    /// `Foundation.URLCredentialStorage.defaultCredential(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultCredential(for:)"))]
    pub fn default_credential(&self, space: &UrlProtectionSpace) -> Option<UrlCredential> {
        let _ = space;
        match self.absent {}
    }

    /// `Foundation.URLCredentialStorage.setDefaultCredential(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDefaultCredential(_:for:)")
    )]
    pub fn set_default_credential_for(
        &self,
        credential: &UrlCredential,
        space: &UrlProtectionSpace,
    ) {
        let _ = (credential, space);
        match self.absent {}
    }

    /// `Foundation.URLCredentialStorage.set(_:for:task:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:for:task:)"))]
    pub fn set_for_task(
        &self,
        credential: &UrlCredential,
        protection_space: &UrlProtectionSpace,
        task: &UrlSessionTask,
    ) {
        let _ = (credential, protection_space, task);
        match self.absent {}
    }

    /// `Foundation.URLCredentialStorage.setDefaultCredential(_:for:task:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDefaultCredential(_:for:task:)")
    )]
    pub fn set_default_credential_for_task(
        &self,
        credential: &UrlCredential,
        protection_space: &UrlProtectionSpace,
        task: &UrlSessionTask,
    ) {
        let _ = (credential, protection_space, task);
        match self.absent {}
    }

    /// `Foundation.URLCredentialStorage.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlCredentialStorage {
        platform.never()
    }
}

/// `Foundation.URL.DirectoryHint`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "Foundation.URL.DirectoryHint"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UrlDirectoryHint {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "isDirectory"))]
    IsDirectory,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "notDirectory"))]
    NotDirectory,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "checkFileSystem"))]
    CheckFileSystem,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inferFromPath"))]
    InferFromPath,
}

/// `Foundation.URLError`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.URLError"))]
pub struct UrlError {
    pub(crate) absent: Absent,
}

impl Clone for UrlError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlError {
    /// `Foundation.URLError.errorCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "errorCode"))]
    pub fn error_code(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLError.errorDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "errorDomain"))]
    pub fn error_domain(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.URLError.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLError.failingURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "failingURL"))]
    pub fn failing_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.URLError.backgroundTaskCancelledReason`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundTaskCancelledReason")
    )]
    pub fn background_task_cancelled_reason(
        &self,
    ) -> Option<UrlErrorBackgroundTaskCancelledReason> {
        match self.absent {}
    }

    /// `Foundation.URLError.downloadTaskResumeData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "downloadTaskResumeData"))]
    pub fn download_task_resume_data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `Foundation.URLError.uploadTaskResumeData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uploadTaskResumeData"))]
    pub fn upload_task_resume_data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `Foundation.URLError.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.cancelled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cancelled"))]
    pub fn cancelled(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.badURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "badURL"))]
    pub fn bad_url(platform: Platform) -> UrlErrorCode {
        platform.never()
    }
}
