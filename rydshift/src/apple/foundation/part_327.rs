// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.volumeMountFromLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeMountFromLocation"))]
    pub fn volume_mount_from_location(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isUbiquitousItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUbiquitousItem"))]
    pub fn is_ubiquitous_item(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousItemHasUnresolvedConflicts`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousItemHasUnresolvedConflicts")
    )]
    pub fn ubiquitous_item_has_unresolved_conflicts(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousItemIsDownloading`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousItemIsDownloading")
    )]
    pub fn ubiquitous_item_is_downloading(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousItemIsUploaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ubiquitousItemIsUploaded"))]
    pub fn ubiquitous_item_is_uploaded(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousItemIsUploading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ubiquitousItemIsUploading"))]
    pub fn ubiquitous_item_is_uploading(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousItemDownloadingStatus`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousItemDownloadingStatus")
    )]
    pub fn ubiquitous_item_downloading_status(&self) -> Option<UrlUbiquitousItemDownloadingStatus> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousItemDownloadingError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousItemDownloadingError")
    )]
    pub fn ubiquitous_item_downloading_error(&self) -> Option<NsError> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousItemUploadingError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousItemUploadingError")
    )]
    pub fn ubiquitous_item_uploading_error(&self) -> Option<NsError> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousItemDownloadRequested`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousItemDownloadRequested")
    )]
    pub fn ubiquitous_item_download_requested(&self) -> Option<bool> {
        match self.absent {}
    }
}

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.ubiquitousItemContainerDisplayName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousItemContainerDisplayName")
    )]
    pub fn ubiquitous_item_container_display_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousItemIsExcludedFromSync`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousItemIsExcludedFromSync")
    )]
    pub fn ubiquitous_item_is_excluded_from_sync(&self) -> Option<bool> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.ubiquitousItemIsExcludedFromSync`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousItemIsExcludedFromSync", set)
    )]
    pub fn set_ubiquitous_item_is_excluded_from_sync(&mut self, value: Option<bool>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousItemIsShared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ubiquitousItemIsShared"))]
    pub fn ubiquitous_item_is_shared(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousSharedItemCurrentUserRole`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousSharedItemCurrentUserRole")
    )]
    pub fn ubiquitous_shared_item_current_user_role(&self) -> Option<UrlUbiquitousSharedItemRole> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousSharedItemCurrentUserPermissions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousSharedItemCurrentUserPermissions")
    )]
    pub fn ubiquitous_shared_item_current_user_permissions(
        &self,
    ) -> Option<UrlUbiquitousSharedItemPermissions> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousSharedItemOwnerNameComponents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousSharedItemOwnerNameComponents")
    )]
    pub fn ubiquitous_shared_item_owner_name_components(&self) -> Option<PersonNameComponents> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousSharedItemMostRecentEditorNameComponents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ubiquitousSharedItemMostRecentEditorNameComponents")
    )]
    pub fn ubiquitous_shared_item_most_recent_editor_name_components(
        &self,
    ) -> Option<PersonNameComponents> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.fileProtection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileProtection"))]
    pub fn file_protection(&self) -> Option<UrlFileProtection> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.fileSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileSize"))]
    pub fn file_size(&self) -> Option<isize> {
        match self.absent {}
    }
}

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.fileAllocatedSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileAllocatedSize"))]
    pub fn file_allocated_size(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.totalFileSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "totalFileSize"))]
    pub fn total_file_size(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.totalFileAllocatedSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "totalFileAllocatedSize"))]
    pub fn total_file_allocated_size(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isAliasFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAliasFile"))]
    pub fn is_alias_file(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.ubiquitousItemIsSyncPaused`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "ubiquitousItemIsSyncPaused",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn ubiquitous_item_is_sync_paused(&self, since: Since26_0) -> Option<bool> {
        let _ = since;
        match self.absent {}
    }
}

/// `Foundation.URLResponse`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.URLResponse"))]
pub struct UrlResponse {
    pub(crate) absent: Absent,
}

impl Clone for UrlResponse {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlResponse {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLResponse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlResponse> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlResponse) -> bool {
        let _ = other;
        match self.absent {}
    }
}
