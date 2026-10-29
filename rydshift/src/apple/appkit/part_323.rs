// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPrintInfo {
    /// Sets `AppKit.NSPrintInfo.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation", set))]
    pub fn set_orientation(&self, value: NsPrintInfoPaperOrientation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.scalingFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scalingFactor"))]
    pub fn scaling_factor(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.scalingFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scalingFactor", set))]
    pub fn set_scaling_factor(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.leftMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftMargin"))]
    pub fn left_margin(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.leftMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftMargin", set))]
    pub fn set_left_margin(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.rightMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightMargin"))]
    pub fn right_margin(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.rightMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightMargin", set))]
    pub fn set_right_margin(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.topMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topMargin"))]
    pub fn top_margin(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.topMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topMargin", set))]
    pub fn set_top_margin(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.bottomMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomMargin"))]
    pub fn bottom_margin(&self) -> f64 {
        match self.absent {}
    }
}

impl NsPrintInfo {
    /// Sets `AppKit.NSPrintInfo.bottomMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomMargin", set))]
    pub fn set_bottom_margin(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.isHorizontallyCentered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHorizontallyCentered"))]
    pub fn is_horizontally_centered(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.isHorizontallyCentered`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isHorizontallyCentered", set)
    )]
    pub fn set_is_horizontally_centered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.isVerticallyCentered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVerticallyCentered"))]
    pub fn is_vertically_centered(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.isVerticallyCentered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVerticallyCentered", set))]
    pub fn set_is_vertically_centered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.horizontalPagination`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalPagination"))]
    pub fn horizontal_pagination(&self) -> NsPrintInfoPaginationMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.horizontalPagination`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalPagination", set))]
    pub fn set_horizontal_pagination(&self, value: NsPrintInfoPaginationMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.verticalPagination`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalPagination"))]
    pub fn vertical_pagination(&self) -> NsPrintInfoPaginationMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.verticalPagination`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalPagination", set))]
    pub fn set_vertical_pagination(&self, value: NsPrintInfoPaginationMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.jobDisposition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "jobDisposition"))]
    pub fn job_disposition(&self) -> NsPrintInfoJobDisposition {
        match self.absent {}
    }
}

impl NsPrintInfo {
    /// Sets `AppKit.NSPrintInfo.jobDisposition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "jobDisposition", set))]
    pub fn set_job_disposition(&self, value: &NsPrintInfoJobDisposition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.printer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printer"))]
    pub fn printer(&self) -> NsPrinter {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintInfo.printer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printer", set))]
    pub fn set_printer(&self, value: &NsPrinter) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.setUpPrintOperationDefaultValues()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setUpPrintOperationDefaultValues()")
    )]
    pub fn set_up_print_operation_default_values(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.imageablePageBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageablePageBounds"))]
    pub fn imageable_page_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.localizedPaperName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedPaperName"))]
    pub fn localized_paper_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.defaultPrinter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultPrinter"))]
    pub fn default_printer(platform: Platform) -> Option<NsPrinter> {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.printSettings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printSettings"))]
    pub fn print_settings(&self) -> NsMutableDictionary {
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.updateFromPMPageFormat()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateFromPMPageFormat()"))]
    pub fn update_from_pm_page_format(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPrintInfo.updateFromPMPrintSettings()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateFromPMPrintSettings()"))]
    pub fn update_from_pm_print_settings(&self) {
        match self.absent {}
    }
}
