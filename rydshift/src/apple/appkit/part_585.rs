// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsExceptionName {
    /// `Foundation.NSExceptionName.draggingException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "draggingException", module = "AppKit")
    )]
    pub fn dragging_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.colorListIOException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "colorListIOException", module = "AppKit")
    )]
    pub fn color_list_io_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.colorListNotEditableException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "colorListNotEditableException", module = "AppKit")
    )]
    pub fn color_list_not_editable_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.badBitmapParametersException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "badBitmapParametersException", module = "AppKit")
    )]
    pub fn bad_bitmap_parameters_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.windowServerCommunicationException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "windowServerCommunicationException",
            module = "AppKit"
        )
    )]
    pub fn window_server_communication_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.fontUnavailableException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fontUnavailableException", module = "AppKit")
    )]
    pub fn font_unavailable_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.NSPPDIncludeNotFoundException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSPPDIncludeNotFoundException", module = "AppKit")
    )]
    pub fn nsppd_include_not_found_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.NSPPDParseException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "NSPPDParseException", module = "AppKit")
    )]
    pub fn nsppd_parse_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.NSPPDIncludeStackOverflowException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSPPDIncludeStackOverflowException",
            module = "AppKit"
        )
    )]
    pub fn nsppd_include_stack_overflow_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.NSPPDIncludeStackUnderflowException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSPPDIncludeStackUnderflowException",
            module = "AppKit"
        )
    )]
    pub fn nsppd_include_stack_underflow_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }
}

impl NsExceptionName {
    /// `Foundation.NSExceptionName.NSRTFPropertyStackOverflowException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "NSRTFPropertyStackOverflowException",
            module = "AppKit"
        )
    )]
    pub fn nsrtf_property_stack_overflow_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.appKitIgnoredException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "appKitIgnoredException", module = "AppKit")
    )]
    pub fn app_kit_ignored_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.badComparisonException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "badComparisonException", module = "AppKit")
    )]
    pub fn bad_comparison_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.imageCacheException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "imageCacheException", module = "AppKit")
    )]
    pub fn image_cache_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.nibLoadingException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "nibLoadingException", module = "AppKit")
    )]
    pub fn nib_loading_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.browserIllegalDelegateException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "browserIllegalDelegateException",
            module = "AppKit"
        )
    )]
    pub fn browser_illegal_delegate_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }
}

impl NsItemProvider {
    /// `Foundation.NSItemProvider.sourceFrame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sourceFrame", module = "AppKit")
    )]
    pub fn source_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `Foundation.NSItemProvider.containerFrame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "containerFrame", module = "AppKit")
    )]
    pub fn container_frame(&self) -> CgRect {
        match self.absent {}
    }
}
