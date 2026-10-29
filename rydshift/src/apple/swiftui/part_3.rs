// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AccessibilityTraits {
    /// `SwiftUICore.AccessibilityTraits.isButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isButton"))]
    pub fn is_button(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.isHeader`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isHeader"))]
    pub fn is_header(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isSelected"))]
    pub fn is_selected(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.isLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isLink"))]
    pub fn is_link(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.isSearchField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isSearchField"))]
    pub fn is_search_field(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.isImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isImage"))]
    pub fn is_image(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.playsSound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "playsSound"))]
    pub fn plays_sound(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.isKeyboardKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isKeyboardKey"))]
    pub fn is_keyboard_key(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.isStaticText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isStaticText"))]
    pub fn is_static_text(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.isSummaryElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isSummaryElement"))]
    pub fn is_summary_element(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }
}

impl AccessibilityTraits {
    /// `SwiftUICore.AccessibilityTraits.updatesFrequently`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "updatesFrequently"))]
    pub fn updates_frequently(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.startsMediaSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "startsMediaSession"))]
    pub fn starts_media_session(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.allowsDirectInteraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowsDirectInteraction")
    )]
    pub fn allows_direct_interaction(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.causesPageTurn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "causesPageTurn"))]
    pub fn causes_page_turn(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.isModal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isModal"))]
    pub fn is_modal(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.isToggle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isToggle"))]
    pub fn is_toggle(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.isTabBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isTabBar"))]
    pub fn is_tab_bar(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTraits.union(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:)"))]
    pub fn union_(&self, other: &AccessibilityTraits) -> AccessibilityTraits {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUICore.AccessibilityTraits.formUnion(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formUnion(_:)"))]
    pub fn form_union(&mut self, other: &AccessibilityTraits) {
        let _ = other;
        match self.absent {}
    }
}

impl AccessibilityTraits {
    /// `SwiftUICore.AccessibilityTraits.intersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(_:)"))]
    pub fn intersection(&self, other: &AccessibilityTraits) -> AccessibilityTraits {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUICore.AccessibilityTraits.formIntersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formIntersection(_:)"))]
    pub fn form_intersection(&mut self, other: &AccessibilityTraits) {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUICore.AccessibilityTraits.symmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "symmetricDifference(_:)"))]
    pub fn symmetric_difference(&self, other: &AccessibilityTraits) -> AccessibilityTraits {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUICore.AccessibilityTraits.formSymmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formSymmetricDifference(_:)"))]
    pub fn form_symmetric_difference(&mut self, other: &AccessibilityTraits) {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUICore.AccessibilityTraits.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, member: &AccessibilityTraits) -> bool {
        let _ = member;
        match self.absent {}
    }

    /// `SwiftUICore.AccessibilityTraits.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(&mut self, member: &AccessibilityTraits) -> Option<AccessibilityTraits> {
        let _ = member;
        match self.absent {}
    }

    /// `SwiftUICore.AccessibilityTraits.update(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(with:)"))]
    pub fn update(&mut self, new_member: &AccessibilityTraits) -> Option<AccessibilityTraits> {
        let _ = new_member;
        match self.absent {}
    }
}

/// `SwiftUI.AccessibilityZoomGestureAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessibilityZoomGestureAction")
)]
pub struct AccessibilityZoomGestureAction {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityZoomGestureAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessibilityZoomGestureAction {
    /// `SwiftUI.AccessibilityZoomGestureAction.direction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "direction"))]
    pub fn direction(&self) -> AccessibilityZoomGestureActionDirection {
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityZoomGestureAction.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> UnitPoint {
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityZoomGestureAction.point`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "point"))]
    pub fn point(&self) -> CgPoint {
        match self.absent {}
    }
}
