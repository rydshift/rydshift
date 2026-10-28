// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlResourceKey {
    /// `Foundation.URLResourceKey.ubiquitousItemDownloadingStatusKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousItemDownloadingStatusKey")
    )]
    pub fn ubiquitous_item_downloading_status_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.ubiquitousItemDownloadingErrorKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousItemDownloadingErrorKey")
    )]
    pub fn ubiquitous_item_downloading_error_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.ubiquitousItemUploadingErrorKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousItemUploadingErrorKey")
    )]
    pub fn ubiquitous_item_uploading_error_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.ubiquitousItemDownloadRequestedKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousItemDownloadRequestedKey")
    )]
    pub fn ubiquitous_item_download_requested_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.ubiquitousItemContainerDisplayNameKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousItemContainerDisplayNameKey")
    )]
    pub fn ubiquitous_item_container_display_name_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.ubiquitousItemIsExcludedFromSyncKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousItemIsExcludedFromSyncKey")
    )]
    pub fn ubiquitous_item_is_excluded_from_sync_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.ubiquitousItemIsSharedKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousItemIsSharedKey")
    )]
    pub fn ubiquitous_item_is_shared_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.ubiquitousSharedItemCurrentUserRoleKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousSharedItemCurrentUserRoleKey")
    )]
    pub fn ubiquitous_shared_item_current_user_role_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.ubiquitousSharedItemCurrentUserPermissionsKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousSharedItemCurrentUserPermissionsKey")
    )]
    pub fn ubiquitous_shared_item_current_user_permissions_key(
        platform: Platform,
    ) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.ubiquitousSharedItemOwnerNameComponentsKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousSharedItemOwnerNameComponentsKey")
    )]
    pub fn ubiquitous_shared_item_owner_name_components_key(platform: Platform) -> UrlResourceKey {
        platform.never()
    }
}

impl UrlResourceKey {
    /// `Foundation.URLResourceKey.ubiquitousSharedItemMostRecentEditorNameComponentsKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "ubiquitousSharedItemMostRecentEditorNameComponentsKey"
        )
    )]
    pub fn ubiquitous_shared_item_most_recent_editor_name_components_key(
        platform: Platform,
    ) -> UrlResourceKey {
        platform.never()
    }

    /// `Foundation.URLResourceKey.ubiquitousItemSupportedSyncControlsKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "ubiquitousItemSupportedSyncControlsKey",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn ubiquitous_item_supported_sync_controls_key(
        platform: Platform,
        since: Since26_0,
    ) -> UrlResourceKey {
        let _ = since;
        platform.never()
    }

    /// `Foundation.URLResourceKey.ubiquitousItemIsSyncPausedKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "ubiquitousItemIsSyncPausedKey",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn ubiquitous_item_is_sync_paused_key(
        platform: Platform,
        since: Since26_0,
    ) -> UrlResourceKey {
        let _ = since;
        platform.never()
    }
}

/// `Foundation.URLResourceValues`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URLResourceValues")
)]
pub struct UrlResourceValues {
    pub(crate) absent: Absent,
}

impl Clone for UrlResourceValues {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlResourceValues {
        platform.never()
    }

    /// `Foundation.URLResourceValues.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.localizedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedName"))]
    pub fn localized_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isRegularFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRegularFile"))]
    pub fn is_regular_file(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDirectory"))]
    pub fn is_directory(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isSymbolicLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSymbolicLink"))]
    pub fn is_symbolic_link(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isVolume`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVolume"))]
    pub fn is_volume(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isPackage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPackage"))]
    pub fn is_package(&self) -> Option<bool> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.isPackage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPackage", set))]
    pub fn set_is_package(&mut self, value: Option<bool>) {
        let _ = value;
        match self.absent {}
    }
}
