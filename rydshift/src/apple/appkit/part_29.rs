// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilitySubrole {
    /// `AppKit.NSAccessibility.Subrole.textLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textLink"))]
    pub fn text_link(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.timeline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "timeline"))]
    pub fn timeline(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.sortButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sortButton"))]
    pub fn sort_button(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.ratingIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ratingIndicator"))]
    pub fn rating_indicator(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.contentList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentList"))]
    pub fn content_list(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.definitionList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "definitionList"))]
    pub fn definition_list(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.fullScreenButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fullScreenButton"))]
    pub fn full_screen_button(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.toggle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toggle"))]
    pub fn toggle(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.switch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "switch"))]
    pub fn switch(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.descriptionList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "descriptionList"))]
    pub fn description_list(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }
}

impl NsAccessibilitySubrole {
    /// `AppKit.NSAccessibility.Subrole.tabButtonSubrole`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tabButtonSubrole"))]
    pub fn tab_button_subrole(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.collectionListSubrole`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "collectionListSubrole")
    )]
    pub fn collection_list_subrole(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.sectionListSubrole`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sectionListSubrole"))]
    pub fn section_list_subrole(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.suggestionSubrole`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "suggestionSubrole", available = "macOS 26.0")
    )]
    pub fn suggestion_subrole(platform: Platform, since: SinceMacos26_0) -> NsAccessibilitySubrole {
        let _ = since;
        platform.never()
    }
}

/// `AppKit.NSAccessibilityUnits`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSAccessibilityUnits"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsAccessibilityUnits {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inches"))]
    Inches,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "centimeters"))]
    Centimeters,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "points"))]
    Points,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "picas"))]
    Picas,
}

/// `AppKit.NSActionCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSActionCell", main_actor)
)]
pub struct NsActionCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsActionCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsActionCell {
    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSActionCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsActionCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsActionCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsActionCell {
    /// `AppKit.NSActionCell.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag"))]
    pub fn tag(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSActionCell.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag", set))]
    pub fn set_tag(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSActionCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsActionCell {
        main.never()
    }

    /// `AppKit.NSActionCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsActionCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSActionCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsActionCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSActionCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsActionCell {
        let _ = coder;
        main.never()
    }
}
