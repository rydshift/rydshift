// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.labelNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "labelNumber"))]
    pub fn label_number(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.labelNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "labelNumber", set))]
    pub fn set_label_number(&mut self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.localizedLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedLabel"))]
    pub fn localized_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.fileIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileIdentifier"))]
    pub fn file_identifier(&self) -> Option<u64> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.fileContentIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileContentIdentifier"))]
    pub fn file_content_identifier(&self) -> Option<i64> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.preferredIOBlockSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredIOBlockSize"))]
    pub fn preferred_io_block_size(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isReadable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isReadable"))]
    pub fn is_readable(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isWritable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isWritable"))]
    pub fn is_writable(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isExecutable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExecutable"))]
    pub fn is_executable(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.fileSecurity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileSecurity"))]
    pub fn file_security(&self) -> Option<NsFileSecurity> {
        match self.absent {}
    }
}

impl UrlResourceValues {
    /// Sets `Foundation.URLResourceValues.fileSecurity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileSecurity", set))]
    pub fn set_file_security(&mut self, value: Option<&NsFileSecurity>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isExcludedFromBackup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExcludedFromBackup"))]
    pub fn is_excluded_from_backup(&self) -> Option<bool> {
        match self.absent {}
    }

    /// Sets `Foundation.URLResourceValues.isExcludedFromBackup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExcludedFromBackup", set))]
    pub fn set_is_excluded_from_backup(&mut self, value: Option<bool>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.tagNames`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tagNames", available = "macOS 15.0")
    )]
    pub fn tag_names(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path"))]
    pub fn path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.canonicalPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canonicalPath"))]
    pub fn canonical_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isMountTrigger`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMountTrigger"))]
    pub fn is_mount_trigger(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.documentIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentIdentifier"))]
    pub fn document_identifier(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.addedToDirectoryDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "addedToDirectoryDate"))]
    pub fn added_to_directory_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.mayHaveExtendedAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mayHaveExtendedAttributes"))]
    pub fn may_have_extended_attributes(&self) -> Option<bool> {
        match self.absent {}
    }
}

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.isPurgeable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPurgeable"))]
    pub fn is_purgeable(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.isSparse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSparse"))]
    pub fn is_sparse(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.mayShareFileContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mayShareFileContent"))]
    pub fn may_share_file_content(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.directoryEntryCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "directoryEntryCount"))]
    pub fn directory_entry_count(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeLocalizedFormatDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "volumeLocalizedFormatDescription")
    )]
    pub fn volume_localized_format_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeTotalCapacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeTotalCapacity"))]
    pub fn volume_total_capacity(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeAvailableCapacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeAvailableCapacity"))]
    pub fn volume_available_capacity(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeAvailableCapacityForImportantUsage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "volumeAvailableCapacityForImportantUsage")
    )]
    pub fn volume_available_capacity_for_important_usage(&self) -> Option<i64> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeAvailableCapacityForOpportunisticUsage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "volumeAvailableCapacityForOpportunisticUsage")
    )]
    pub fn volume_available_capacity_for_opportunistic_usage(&self) -> Option<i64> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.volumeResourceCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "volumeResourceCount"))]
    pub fn volume_resource_count(&self) -> Option<isize> {
        match self.absent {}
    }
}
