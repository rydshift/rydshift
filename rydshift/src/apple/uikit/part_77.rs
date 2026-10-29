// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAttachmentBehavior {
    /// `UIKit.UIAttachmentBehavior.attachedBehaviorType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachedBehaviorType"))]
    pub fn attached_behavior_type(&self) -> UiAttachmentBehaviorAttachmentType {
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.anchorPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchorPoint"))]
    pub fn anchor_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.anchorPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchorPoint", set))]
    pub fn set_anchor_point(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length", set))]
    pub fn set_length(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.damping`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "damping"))]
    pub fn damping(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.damping`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "damping", set))]
    pub fn set_damping(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.frequency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frequency"))]
    pub fn frequency(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.frequency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frequency", set))]
    pub fn set_frequency(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.frictionTorque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frictionTorque"))]
    pub fn friction_torque(&self) -> f64 {
        match self.absent {}
    }
}

impl UiAttachmentBehavior {
    /// Sets `UIKit.UIAttachmentBehavior.frictionTorque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frictionTorque", set))]
    pub fn set_friction_torque(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.attachmentRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachmentRange"))]
    pub fn attachment_range(&self) -> UiFloatRange {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.attachmentRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachmentRange", set))]
    pub fn set_attachment_range(&self, value: UiFloatRange) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAttachmentBehavior {
        main.never()
    }
}

/// `UIKit.UIAttachmentBehavior.AttachmentType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIAttachmentBehavior.AttachmentType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAttachmentBehaviorAttachmentType(pub isize);

impl UiAttachmentBehaviorAttachmentType {
    /// `UIKit.UIAttachmentBehavior.AttachmentType.items`.
    pub const ITEMS: UiAttachmentBehaviorAttachmentType = UiAttachmentBehaviorAttachmentType(0);

    /// `UIKit.UIAttachmentBehavior.AttachmentType.anchor`.
    pub const ANCHOR: UiAttachmentBehaviorAttachmentType = UiAttachmentBehaviorAttachmentType(1);
}

/// `UIKit.UIBackgroundConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIBackgroundConfiguration")
)]
pub struct UiBackgroundConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiBackgroundConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiBackgroundConfiguration {
    /// `UIKit.UIBackgroundConfiguration.clear()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "clear()"))]
    pub fn clear(platform: Platform) -> UiBackgroundConfiguration {
        platform.never()
    }

    /// `UIKit.UIBackgroundConfiguration.listCell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "listCell()"))]
    pub fn list_cell(platform: Platform) -> UiBackgroundConfiguration {
        platform.never()
    }

    /// `UIKit.UIBackgroundConfiguration.listHeader()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "listHeader()"))]
    pub fn list_header(platform: Platform) -> UiBackgroundConfiguration {
        platform.never()
    }

    /// `UIKit.UIBackgroundConfiguration.listFooter()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "listFooter()"))]
    pub fn list_footer(platform: Platform) -> UiBackgroundConfiguration {
        platform.never()
    }

    /// `UIKit.UIBackgroundConfiguration.listAccompaniedSidebarCell()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "listAccompaniedSidebarCell()")
    )]
    pub fn list_accompanied_sidebar_cell(platform: Platform) -> UiBackgroundConfiguration {
        platform.never()
    }

    /// `UIKit.UIBackgroundConfiguration.updated(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updated(for:)"))]
    pub fn updated(&self, state: &AnyUiConfigurationState) -> UiBackgroundConfiguration {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.customView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customView"))]
    pub fn custom_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBackgroundConfiguration.customView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customView", set))]
    pub fn set_custom_view(&mut self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.cornerRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadius"))]
    pub fn corner_radius(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIBackgroundConfiguration.cornerRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadius", set))]
    pub fn set_corner_radius(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
