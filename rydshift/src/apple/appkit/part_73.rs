// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBindingOption {
    /// `AppKit.NSBindingOption.displayName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "displayName"))]
    pub fn display_name(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.displayPattern`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "displayPattern"))]
    pub fn display_pattern(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.contentPlacementTag`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "contentPlacementTag")
    )]
    pub fn content_placement_tag(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.handlesContentAsCompoundValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "handlesContentAsCompoundValue")
    )]
    pub fn handles_content_as_compound_value(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.insertsNullPlaceholder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "insertsNullPlaceholder")
    )]
    pub fn inserts_null_placeholder(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.invokesSeparatelyWithArrayObjects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "invokesSeparatelyWithArrayObjects")
    )]
    pub fn invokes_separately_with_array_objects(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.multipleValuesPlaceholder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "multipleValuesPlaceholder")
    )]
    pub fn multiple_values_placeholder(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.noSelectionPlaceholder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "noSelectionPlaceholder")
    )]
    pub fn no_selection_placeholder(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.notApplicablePlaceholder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "notApplicablePlaceholder")
    )]
    pub fn not_applicable_placeholder(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.nullPlaceholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nullPlaceholder"))]
    pub fn null_placeholder(platform: Platform) -> NsBindingOption {
        platform.never()
    }
}

impl NsBindingOption {
    /// `AppKit.NSBindingOption.raisesForNotApplicableKeys`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "raisesForNotApplicableKeys")
    )]
    pub fn raises_for_not_applicable_keys(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.predicateFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "predicateFormat"))]
    pub fn predicate_format(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.selectorName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectorName"))]
    pub fn selector_name(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.selectsAllWhenSettingContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectsAllWhenSettingContent")
    )]
    pub fn selects_all_when_setting_content(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.validatesImmediately`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "validatesImmediately")
    )]
    pub fn validates_immediately(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.valueTransformerName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "valueTransformerName")
    )]
    pub fn value_transformer_name(platform: Platform) -> NsBindingOption {
        platform.never()
    }

    /// `AppKit.NSBindingOption.valueTransformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "valueTransformer"))]
    pub fn value_transformer(platform: Platform) -> NsBindingOption {
        platform.never()
    }
}

/// `AppKit.NSBindingSelectionMarker`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSBindingSelectionMarker")
)]
pub struct NsBindingSelectionMarker {
    pub(crate) absent: Absent,
}

impl Clone for NsBindingSelectionMarker {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsBindingSelectionMarker {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSBindingSelectionMarker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsBindingSelectionMarker> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsBindingSelectionMarker) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsBindingSelectionMarker {
    /// `AppKit.NSBindingSelectionMarker.multipleValues`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "multipleValues"))]
    pub fn multiple_values(platform: Platform) -> NsBindingSelectionMarker {
        platform.never()
    }

    /// `AppKit.NSBindingSelectionMarker.noSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "noSelection"))]
    pub fn no_selection(platform: Platform) -> NsBindingSelectionMarker {
        platform.never()
    }

    /// `AppKit.NSBindingSelectionMarker.notApplicable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "notApplicable"))]
    pub fn not_applicable(platform: Platform) -> NsBindingSelectionMarker {
        platform.never()
    }
}

/// `AppKit.NSBitmapImageRep`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSBitmapImageRep"))]
pub struct NsBitmapImageRep {
    pub(crate) absent: Absent,
}

impl Clone for NsBitmapImageRep {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsBitmapImageRep {
    /// The value as a `AppKit.NSImageRep`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_image_rep(&self) -> NsImageRep {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSBitmapImageRep`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsBitmapImageRep> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsBitmapImageRep) -> bool {
        let _ = other;
        match self.absent {}
    }
}
