// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.volumeSupportsCompression`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeSupportsCompression"))]
    pub fn volume_supports_compression(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeSupportsFileCloning`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeSupportsFileCloning"))]
    pub fn volume_supports_file_cloning(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeSupportsSwapRenaming`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "volumeSupportsSwapRenaming")
    )]
    pub fn volume_supports_swap_renaming(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeSupportsExclusiveRenaming`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "volumeSupportsExclusiveRenaming")
    )]
    pub fn volume_supports_exclusive_renaming(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeSupportsImmutableFiles`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "volumeSupportsImmutableFiles")
    )]
    pub fn volume_supports_immutable_files(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeSupportsAccessPermissions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "volumeSupportsAccessPermissions")
    )]
    pub fn volume_supports_access_permissions(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeTypeName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeTypeName"))]
    pub fn volume_type_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeSubtype`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeSubtype"))]
    pub fn volume_subtype(&self) -> Option<isize> {
        match self.absent {}
    }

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
}

impl UrlResourceValues {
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
}

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.ubiquitousItemIsShared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ubiquitousItemIsShared"))]
    pub fn ubiquitous_item_is_shared(&self) -> Option<bool> {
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

    /// `Foundation.URLResourceValues.fileSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileSize"))]
    pub fn file_size(&self) -> Option<isize> {
        match self.absent {}
    }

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
