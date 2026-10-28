// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPrintOperation {
    /// `AppKit.NSPrintOperation.init(view:printInfo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:printInfo:)"))]
    pub fn with_view_print_info(
        main: MainThread,
        view: &NsView,
        print_info: &NsPrintInfo,
    ) -> NsPrintOperation {
        let _ = (view, print_info);
        main.never()
    }

    /// `AppKit.NSPrintOperation.pdfOperation(with:inside:to:printInfo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "pdfOperation(with:inside:to:printInfo:)")
    )]
    pub fn pdf_operation_with_inside_to_print_info(
        main: MainThread,
        view: &NsView,
        rect: CgRect,
        data: &NsMutableData,
        print_info: &NsPrintInfo,
    ) -> NsPrintOperation {
        let _ = (view, rect, data, print_info);
        main.never()
    }

    /// `AppKit.NSPrintOperation.pdfOperation(with:inside:toPath:printInfo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "pdfOperation(with:inside:toPath:printInfo:)")
    )]
    pub fn pdf_operation_with_inside_to_path_print_info(
        main: MainThread,
        view: &NsView,
        rect: CgRect,
        path: &str,
        print_info: &NsPrintInfo,
    ) -> NsPrintOperation {
        let _ = (view, rect, path, print_info);
        main.never()
    }

    /// `AppKit.NSPrintOperation.epsOperation(with:inside:to:printInfo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "epsOperation(with:inside:to:printInfo:)")
    )]
    pub fn eps_operation_with_inside_to_print_info(
        main: MainThread,
        view: &NsView,
        rect: CgRect,
        data: &NsMutableData,
        print_info: &NsPrintInfo,
    ) -> NsPrintOperation {
        let _ = (view, rect, data, print_info);
        main.never()
    }

    /// `AppKit.NSPrintOperation.epsOperation(with:inside:toPath:printInfo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "epsOperation(with:inside:toPath:printInfo:)")
    )]
    pub fn eps_operation_with_inside_to_path_print_info(
        main: MainThread,
        view: &NsView,
        rect: CgRect,
        path: &str,
        print_info: &NsPrintInfo,
    ) -> NsPrintOperation {
        let _ = (view, rect, path, print_info);
        main.never()
    }

    /// `AppKit.NSPrintOperation.init(view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:)"))]
    pub fn with_view(main: MainThread, view: &NsView) -> NsPrintOperation {
        let _ = view;
        main.never()
    }

    /// `AppKit.NSPrintOperation.pdfOperation(with:inside:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "pdfOperation(with:inside:to:)")
    )]
    pub fn pdf_operation_with_inside_to(
        main: MainThread,
        view: &NsView,
        rect: CgRect,
        data: &NsMutableData,
    ) -> NsPrintOperation {
        let _ = (view, rect, data);
        main.never()
    }

    /// `AppKit.NSPrintOperation.epsOperation(with:inside:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "epsOperation(with:inside:to:)")
    )]
    pub fn eps_operation_with_inside_to(
        main: MainThread,
        view: &NsView,
        rect: CgRect,
        data: Option<&NsMutableData>,
    ) -> NsPrintOperation {
        let _ = (view, rect, data);
        main.never()
    }

    /// `AppKit.NSPrintOperation.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(main: MainThread) -> Option<NsPrintOperation> {
        main.never()
    }

    /// Sets `AppKit.NSPrintOperation.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current", set))]
    pub fn set_current(main: MainThread, value: Option<&NsPrintOperation>) {
        let _ = value;
        main.never()
    }
}

impl NsPrintOperation {
    /// `AppKit.NSPrintOperation.isCopyingOperation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCopyingOperation"))]
    pub fn is_copying_operation(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.preferredRenderingQuality`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredRenderingQuality"))]
    pub fn preferred_rendering_quality(&self) -> NsPrintOperationRenderingQuality {
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.jobTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "jobTitle"))]
    pub fn job_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintOperation.jobTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "jobTitle", set))]
    pub fn set_job_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.showsPrintPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsPrintPanel"))]
    pub fn shows_print_panel(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintOperation.showsPrintPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsPrintPanel", set))]
    pub fn set_shows_print_panel(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.showsProgressPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsProgressPanel"))]
    pub fn shows_progress_panel(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintOperation.showsProgressPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsProgressPanel", set))]
    pub fn set_shows_progress_panel(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.printPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printPanel"))]
    pub fn print_panel(&self) -> NsPrintPanel {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintOperation.printPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printPanel", set))]
    pub fn set_print_panel(&self, value: &NsPrintPanel) {
        let _ = value;
        match self.absent {}
    }
}
