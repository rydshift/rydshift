// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBindingName {
    /// `AppKit.NSBindingName.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsBindingName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSBindingName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsBindingName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSBindingName.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignment"))]
    pub fn alignment(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alternateImage"))]
    pub fn alternate_image(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.alternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alternateTitle"))]
    pub fn alternate_title(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.animate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "animate"))]
    pub fn animate(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.animationDelay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "animationDelay"))]
    pub fn animation_delay(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.argument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "argument"))]
    pub fn argument(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "attributedString"))]
    pub fn attributed_string(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.contentArray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentArray"))]
    pub fn content_array(platform: Platform) -> NsBindingName {
        platform.never()
    }
}

impl NsBindingName {
    /// `AppKit.NSBindingName.contentArrayForMultipleSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "contentArrayForMultipleSelection")
    )]
    pub fn content_array_for_multiple_selection(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "content"))]
    pub fn content(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.contentDictionary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentDictionary"))]
    pub fn content_dictionary(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.contentHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentHeight"))]
    pub fn content_height(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.contentObject`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentObject"))]
    pub fn content_object(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.contentObjects`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentObjects"))]
    pub fn content_objects(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.contentSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentSet"))]
    pub fn content_set(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.contentValues`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentValues"))]
    pub fn content_values(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.contentWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentWidth"))]
    pub fn content_width(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.criticalValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "criticalValue"))]
    pub fn critical_value(platform: Platform) -> NsBindingName {
        platform.never()
    }
}

impl NsBindingName {
    /// `AppKit.NSBindingName.data`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "data"))]
    pub fn data(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.displayPatternTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "displayPatternTitle")
    )]
    pub fn display_pattern_title(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.displayPatternValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "displayPatternValue")
    )]
    pub fn display_pattern_value(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.documentEdited`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "documentEdited"))]
    pub fn document_edited(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.doubleClickArgument`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "doubleClickArgument")
    )]
    pub fn double_click_argument(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.doubleClickTarget`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "doubleClickTarget"))]
    pub fn double_click_target(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.editable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "editable"))]
    pub fn editable(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.enabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "enabled"))]
    pub fn enabled(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.excludedKeys`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "excludedKeys"))]
    pub fn excluded_keys(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.filterPredicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "filterPredicate"))]
    pub fn filter_predicate(platform: Platform) -> NsBindingName {
        platform.never()
    }
}
