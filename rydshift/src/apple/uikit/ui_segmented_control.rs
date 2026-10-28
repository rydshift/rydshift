// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISegmentedControl`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISegmentedControl", main_actor)
)]
pub struct UiSegmentedControl {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSegmentedControl {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSegmentedControl {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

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

    /// The value, where `object` is a `UIKit.UISegmentedControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSegmentedControl> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSegmentedControl) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSegmentedControl {
    /// `UIKit.UISegmentedControl.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiSegmentedControl {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UISegmentedControl.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSegmentedControl> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISegmentedControl.init(items:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(items:)"))]
    pub fn with_items(main: MainThread, items: Option<&[&NsObject]>) -> UiSegmentedControl {
        let _ = items;
        main.never()
    }

    /// `UIKit.UISegmentedControl.init(frame:actions:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:actions:)"))]
    pub fn with_frame_actions(
        main: MainThread,
        frame: CgRect,
        actions: &[&UiAction],
    ) -> UiSegmentedControl {
        let _ = (frame, actions);
        main.never()
    }

    /// `UIKit.UISegmentedControl.insertSegment(action:at:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertSegment(action:at:animated:)")
    )]
    pub fn insert_segment_action_at_animated(
        &self,
        action: &UiAction,
        segment: isize,
        animated: bool,
    ) {
        let _ = (action, segment, animated);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.setAction(_:forSegmentAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAction(_:forSegmentAt:)"))]
    pub fn set_action(&self, action: &UiAction, segment: isize) {
        let _ = (action, segment);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.actionForSegment(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "actionForSegment(at:)"))]
    pub fn action_for_segment(&self, segment: isize) -> Option<UiAction> {
        let _ = segment;
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.segmentIndex(identifiedBy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "segmentIndex(identifiedBy:)"))]
    pub fn segment_index(&self, action_identifier: &UiActionIdentifier) -> isize {
        let _ = action_identifier;
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.isMomentary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMomentary"))]
    pub fn is_momentary(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISegmentedControl.isMomentary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMomentary", set))]
    pub fn set_is_momentary(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiSegmentedControl {
    /// `UIKit.UISegmentedControl.numberOfSegments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfSegments"))]
    pub fn number_of_segments(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.apportionsSegmentWidthsByContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "apportionsSegmentWidthsByContent")
    )]
    pub fn apportions_segment_widths_by_content(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISegmentedControl.apportionsSegmentWidthsByContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "apportionsSegmentWidthsByContent", set)
    )]
    pub fn set_apportions_segment_widths_by_content(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.insertSegment(withTitle:at:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertSegment(withTitle:at:animated:)")
    )]
    pub fn insert_segment_with_title_at_animated(
        &self,
        title: Option<&str>,
        segment: isize,
        animated: bool,
    ) {
        let _ = (title, segment, animated);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.insertSegment(with:at:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertSegment(with:at:animated:)")
    )]
    pub fn insert_segment_with_at_animated(
        &self,
        image: Option<&UiImage>,
        segment: isize,
        animated: bool,
    ) {
        let _ = (image, segment, animated);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.removeSegment(at:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeSegment(at:animated:)"))]
    pub fn remove_segment(&self, segment: isize, animated: bool) {
        let _ = (segment, animated);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.removeAllSegments()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllSegments()"))]
    pub fn remove_all_segments(&self) {
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.setTitle(_:forSegmentAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTitle(_:forSegmentAt:)"))]
    pub fn set_title(&self, title: Option<&str>, segment: isize) {
        let _ = (title, segment);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.titleForSegment(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "titleForSegment(at:)"))]
    pub fn title_for_segment(&self, segment: isize) -> Option<String> {
        let _ = segment;
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.setImage(_:forSegmentAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setImage(_:forSegmentAt:)"))]
    pub fn set_image(&self, image: Option<&UiImage>, segment: isize) {
        let _ = (image, segment);
        match self.absent {}
    }
}
