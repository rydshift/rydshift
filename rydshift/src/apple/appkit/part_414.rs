// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl<SuggestionItemType> NsSuggestionItem<SuggestionItemType> {
    /// `AppKit.NSSuggestionItem.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip"))]
    pub fn tool_tip(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSuggestionItem.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip", set))]
    pub fn set_tool_tip(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSuggestionItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSuggestionItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&mut self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSuggestionItem.init(representedValue:title:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(representedValue:title:)"))]
    pub fn with_represented_value_title(
        platform: Platform,
        represented_value: SuggestionItemType,
        title: &str,
    ) -> NsSuggestionItem<SuggestionItemType>
    where
        SuggestionItemType: Copy,
    {
        let _ = (represented_value, title);
        platform.never()
    }

    /// `AppKit.NSSuggestionItem.init(representedValue:attributedTitle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(representedValue:attributedTitle:)")
    )]
    pub fn with_represented_value_attributed_title(
        platform: Platform,
        represented_value: SuggestionItemType,
        attributed_title: &AttributedString,
    ) -> NsSuggestionItem<SuggestionItemType>
    where
        SuggestionItemType: Copy,
    {
        let _ = (represented_value, attributed_title);
        platform.never()
    }
}

/// `AppKit.NSSuggestionItemResponse`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSSuggestionItemResponse")
)]
pub struct NsSuggestionItemResponse<SuggestionItemType> {
    pub(crate) absent: Absent,
    suggestion_item_type: PhantomData<SuggestionItemType>,
}

impl<SuggestionItemType> Clone for NsSuggestionItemResponse<SuggestionItemType> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.suggestion_item_type;
        match self.absent {}
    }
}

impl<SuggestionItemType> NsSuggestionItemResponse<SuggestionItemType> {
    /// `AppKit.NSSuggestionItemResponse.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsSuggestionItemResponse<SuggestionItemType> {
        platform.never()
    }
}

/// `AppKit.NSSuggestionItemResponse.Highlight`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSuggestionItemResponse.Highlight")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSuggestionItemResponseHighlight {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "firstSelectableItem"))]
    FirstSelectableItem,
}

/// `AppKit.NSSuggestionItemResponse.Phase`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSuggestionItemResponse.Phase")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSuggestionItemResponsePhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "intermediate"))]
    Intermediate,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "final"))]
    Final,
}

/// `AppKit.NSSuggestionItemSection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSSuggestionItemSection")
)]
pub struct NsSuggestionItemSection<SuggestionItemType> {
    pub(crate) absent: Absent,
    suggestion_item_type: PhantomData<SuggestionItemType>,
}

impl<SuggestionItemType> Clone for NsSuggestionItemSection<SuggestionItemType> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.suggestion_item_type;
        match self.absent {}
    }
}

impl<SuggestionItemType> NsSuggestionItemSection<SuggestionItemType> {
    /// `AppKit.NSSuggestionItemSection.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSuggestionItemSection.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

/// `AppKit.NSSwitch`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSSwitch", main_actor))]
pub struct NsSwitch {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSwitch {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSwitch {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSwitch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSwitch> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSwitch) -> bool {
        let _ = other;
        match self.absent {}
    }
}
