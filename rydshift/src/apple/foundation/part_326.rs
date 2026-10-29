// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.volumeSupportsCasePreservedNames`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "volumeSupportsCasePreservedNames")
    )]
    pub fn volume_supports_case_preserved_names(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeSupportsRootDirectoryDates`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "volumeSupportsRootDirectoryDates")
    )]
    pub fn volume_supports_root_directory_dates(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeSupportsVolumeSizes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeSupportsVolumeSizes"))]
    pub fn volume_supports_volume_sizes(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeSupportsRenaming`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeSupportsRenaming"))]
    pub fn volume_supports_renaming(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeSupportsAdvisoryFileLocking`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "volumeSupportsAdvisoryFileLocking")
    )]
    pub fn volume_supports_advisory_file_locking(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeSupportsExtendedSecurity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "volumeSupportsExtendedSecurity")
    )]
    pub fn volume_supports_extended_security(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeIsBrowsable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeIsBrowsable"))]
    pub fn volume_is_browsable(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeMaximumFileSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeMaximumFileSize"))]
    pub fn volume_maximum_file_size(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeIsEjectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeIsEjectable"))]
    pub fn volume_is_ejectable(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeIsRemovable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeIsRemovable"))]
    pub fn volume_is_removable(&self) -> Option<bool> {
        match self.absent {}
    }
}

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.volumeIsInternal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeIsInternal"))]
    pub fn volume_is_internal(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeIsAutomounted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeIsAutomounted"))]
    pub fn volume_is_automounted(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeIsLocal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeIsLocal"))]
    pub fn volume_is_local(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeIsReadOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeIsReadOnly"))]
    pub fn volume_is_read_only(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeCreationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeCreationDate"))]
    pub fn volume_creation_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeURLForRemounting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeURLForRemounting"))]
    pub fn volume_url_for_remounting(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeUUIDString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeUUIDString"))]
    pub fn volume_uuid_string(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeName"))]
    pub fn volume_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.volumeName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeName", set))]
    pub fn set_volume_name(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeLocalizedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeLocalizedName"))]
    pub fn volume_localized_name(&self) -> Option<String> {
        match self.absent {}
    }
}

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.volumeIsEncrypted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeIsEncrypted"))]
    pub fn volume_is_encrypted(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeIsRootFileSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeIsRootFileSystem"))]
    pub fn volume_is_root_file_system(&self) -> Option<bool> {
        match self.absent {}
    }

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
}
