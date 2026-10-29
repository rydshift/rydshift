// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIVideoEditorControllerDelegate`, which a type conforms to through an adapter: `AnyUiVideoEditorControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIVideoEditorControllerDelegate")
)]
pub trait UiVideoEditorControllerDelegate: Sized + 'static {
    /// `UIKit.UIVideoEditorControllerDelegate.videoEditorController(_:didSaveEditedVideoToPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "videoEditorController(_:didSaveEditedVideoToPath:)")
    )]
    fn video_editor_controller(
        &self,
        main: MainThread,
        editor: UiVideoEditorController,
        edited_video_path: String,
    ) {
        let _ = (editor, edited_video_path);
        main.never()
    }

    /// `UIKit.UIVideoEditorControllerDelegate.videoEditorControllerDidCancel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "videoEditorControllerDidCancel(_:)")
    )]
    fn video_editor_controller_did_cancel(
        &self,
        main: MainThread,
        editor: UiVideoEditorController,
    ) {
        let _ = editor;
        main.never()
    }
}

/// `UIKit.UIView`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIView", main_actor))]
pub struct UiView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiView {
    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiView {
    /// `UIKit.UIView.unregisterForTraitChanges(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unregisterForTraitChanges(_:)")
    )]
    pub fn unregister_for_trait_changes(&self, registration: &AnyUiTraitChangeRegistration) {
        let _ = registration;
        match self.absent {}
    }

    /// `UIKit.UIView.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides"))]
    pub fn trait_overrides(&self) -> UiTraitOverrides {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides", set))]
    pub fn set_trait_overrides(&self, value: &UiTraitOverrides) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.addInteraction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addInteraction(_:)"))]
    pub fn add_interaction(&self, interaction: &AnyUiInteraction) {
        let _ = interaction;
        match self.absent {}
    }

    /// `UIKit.UIView.removeInteraction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeInteraction(_:)"))]
    pub fn remove_interaction(&self, interaction: &AnyUiInteraction) {
        let _ = interaction;
        match self.absent {}
    }

    /// `UIKit.UIView.interactions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interactions"))]
    pub fn interactions(&self) -> Vec<AnyUiInteraction> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.interactions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interactions", set))]
    pub fn set_interactions(&self, value: &[&AnyUiInteraction]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.endEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endEditing(_:)"))]
    pub fn end_editing(&self, force: bool) -> bool {
        let _ = force;
        match self.absent {}
    }

    /// `UIKit.UIView.showsLargeContentViewer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsLargeContentViewer"))]
    pub fn shows_large_content_viewer(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.showsLargeContentViewer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsLargeContentViewer", set)
    )]
    pub fn set_shows_large_content_viewer(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiView {
    /// `UIKit.UIView.largeContentTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "largeContentTitle"))]
    pub fn large_content_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.largeContentTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "largeContentTitle", set))]
    pub fn set_large_content_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.largeContentImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "largeContentImage"))]
    pub fn large_content_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.largeContentImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "largeContentImage", set))]
    pub fn set_large_content_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.scalesLargeContentImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scalesLargeContentImage"))]
    pub fn scales_large_content_image(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.scalesLargeContentImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scalesLargeContentImage", set)
    )]
    pub fn set_scales_large_content_image(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.largeContentImageInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "largeContentImageInsets"))]
    pub fn large_content_image_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.largeContentImageInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "largeContentImageInsets", set)
    )]
    pub fn set_large_content_image_insets(&self, value: UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiView> {
        let _ = coder;
        main.never()
    }
}
