// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPrintInfoAttributeKey {
    /// `AppKit.NSPrintInfo.AttributeKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsPrintInfoAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsPrintInfoAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.paperName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "paperName"))]
    pub fn paper_name(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.paperSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "paperSize"))]
    pub fn paper_size(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "orientation"))]
    pub fn orientation(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.scalingFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "scalingFactor"))]
    pub fn scaling_factor(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.leftMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leftMargin"))]
    pub fn left_margin(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.rightMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rightMargin"))]
    pub fn right_margin(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.topMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topMargin"))]
    pub fn top_margin(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.bottomMargin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottomMargin"))]
    pub fn bottom_margin(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }
}

impl NsPrintInfoAttributeKey {
    /// `AppKit.NSPrintInfo.AttributeKey.horizontallyCentered`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "horizontallyCentered")
    )]
    pub fn horizontally_centered(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.verticallyCentered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "verticallyCentered"))]
    pub fn vertically_centered(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.horizontalPagination`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "horizontalPagination")
    )]
    pub fn horizontal_pagination(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.verticalPagination`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "verticalPagination"))]
    pub fn vertical_pagination(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.printer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "printer"))]
    pub fn printer(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.copies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "copies"))]
    pub fn copies(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.allPages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allPages"))]
    pub fn all_pages(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.firstPage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "firstPage"))]
    pub fn first_page(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.lastPage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lastPage"))]
    pub fn last_page(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.mustCollate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mustCollate"))]
    pub fn must_collate(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }
}

impl NsPrintInfoAttributeKey {
    /// `AppKit.NSPrintInfo.AttributeKey.reversePageOrder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "reversePageOrder"))]
    pub fn reverse_page_order(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.jobDisposition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "jobDisposition"))]
    pub fn job_disposition(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.pagesAcross`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pagesAcross"))]
    pub fn pages_across(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.pagesDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pagesDown"))]
    pub fn pages_down(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.time`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "time"))]
    pub fn time(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.detailedErrorReporting`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "detailedErrorReporting")
    )]
    pub fn detailed_error_reporting(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.faxNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "faxNumber"))]
    pub fn fax_number(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.printerName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "printerName"))]
    pub fn printer_name(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.selectionOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectionOnly"))]
    pub fn selection_only(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.jobSavingURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "jobSavingURL"))]
    pub fn job_saving_url(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }
}

impl NsPrintInfoAttributeKey {
    /// `AppKit.NSPrintInfo.AttributeKey.jobSavingFileNameExtensionHidden`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "jobSavingFileNameExtensionHidden")
    )]
    pub fn job_saving_file_name_extension_hidden(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.headerAndFooter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "headerAndFooter"))]
    pub fn header_and_footer(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }
}
