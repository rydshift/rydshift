// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBindingName {
    /// `AppKit.NSBindingName.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectedIndex"))]
    pub fn selected_index(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.selectedLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectedLabel"))]
    pub fn selected_label(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.selectedObject`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectedObject"))]
    pub fn selected_object(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.selectedObjects`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectedObjects"))]
    pub fn selected_objects(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.selectedTag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectedTag"))]
    pub fn selected_tag(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.selectedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectedValue"))]
    pub fn selected_value(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.selectedValues`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectedValues"))]
    pub fn selected_values(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.selectionIndexes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectionIndexes"))]
    pub fn selection_indexes(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.selectionIndexPaths`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectionIndexPaths")
    )]
    pub fn selection_index_paths(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sortDescriptors"))]
    pub fn sort_descriptors(platform: Platform) -> NsBindingName {
        platform.never()
    }
}

impl NsBindingName {
    /// `AppKit.NSBindingName.target`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "target"))]
    pub fn target(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textColor"))]
    pub fn text_color(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title"))]
    pub fn title(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toolTip"))]
    pub fn tool_tip(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.transparent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "transparent"))]
    pub fn transparent(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "value"))]
    pub fn value(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.valuePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "valuePath"))]
    pub fn value_path(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.valueURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "valueURL"))]
    pub fn value_url(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.visible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "visible"))]
    pub fn visible(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.warningValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "warningValue"))]
    pub fn warning_value(platform: Platform) -> NsBindingName {
        platform.never()
    }
}

impl NsBindingName {
    /// `AppKit.NSBindingName.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "width"))]
    pub fn width(platform: Platform) -> NsBindingName {
        platform.never()
    }
}

/// `AppKit.NSBindingOption`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSBindingOption"))]
pub struct NsBindingOption {
    pub(crate) absent: Absent,
}

impl Clone for NsBindingOption {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsBindingOption {
    /// `AppKit.NSBindingOption.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsBindingOption {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSBindingOption.allowsEditingMultipleValuesSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowsEditingMultipleValuesSelection")
    )]
    pub fn allows_editing_multiple_values_selection(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.allowsNullArgument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allowsNullArgument"))]
    pub fn allows_null_argument(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.alwaysPresentsApplicationModalAlerts`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alwaysPresentsApplicationModalAlerts")
    )]
    pub fn always_presents_application_modal_alerts(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.conditionallySetsEditable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "conditionallySetsEditable")
    )]
    pub fn conditionally_sets_editable(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.conditionallySetsEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "conditionallySetsEnabled")
    )]
    pub fn conditionally_sets_enabled(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.conditionallySetsHidden`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "conditionallySetsHidden")
    )]
    pub fn conditionally_sets_hidden(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.continuouslyUpdatesValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "continuouslyUpdatesValue")
    )]
    pub fn continuously_updates_value(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.createsSortDescriptor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "createsSortDescriptor")
    )]
    pub fn creates_sort_descriptor(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.deletesObjectsOnRemove`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "deletesObjectsOnRemove")
    )]
    pub fn deletes_objects_on_remove(platform: Platform) -> NsBindingOption {
        platform.never()
    }
}
