// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAlertStyle {
    /// `AppKit.NSAlert.Style.warning`.
    pub const WARNING: NsAlertStyle = NsAlertStyle(0);

    /// `AppKit.NSAlert.Style.informational`.
    pub const INFORMATIONAL: NsAlertStyle = NsAlertStyle(1);

    /// `AppKit.NSAlert.Style.critical`.
    pub const CRITICAL: NsAlertStyle = NsAlertStyle(2);
}

/// `AppKit.NSAlignmentFeedbackFilter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSAlignmentFeedbackFilter")
)]
pub struct NsAlignmentFeedbackFilter {
    pub(crate) absent: Absent,
}

impl Clone for NsAlignmentFeedbackFilter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAlignmentFeedbackFilter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAlignmentFeedbackFilter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAlignmentFeedbackFilter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAlignmentFeedbackFilter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAlignmentFeedbackFilter {
    /// `AppKit.NSAlignmentFeedbackFilter.inputEventMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputEventMask"))]
    pub fn input_event_mask(platform: Platform) -> NsEventEventTypeMask {
        platform.never()
    }

    /// `AppKit.NSAlignmentFeedbackFilter.update(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(with:)"))]
    pub fn update_with(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSAlignmentFeedbackFilter.update(withPanRecognizer:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(withPanRecognizer:)"))]
    pub fn update_with_pan_recognizer(&self, pan_recognizer: &NsPanGestureRecognizer) {
        let _ = pan_recognizer;
        match self.absent {}
    }

    /// `AppKit.NSAlignmentFeedbackFilter.alignmentFeedbackTokenForMovement(in:previousPoint:alignedPoint:defaultPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "alignmentFeedbackTokenForMovement(in:previousPoint:alignedPoint:defaultPoint:)"
        )
    )]
    pub fn alignment_feedback_token_for_movement(
        &self,
        view: Option<&NsView>,
        previous_point: CgPoint,
        aligned_point: CgPoint,
        default_point: CgPoint,
    ) -> Option<AnyNsAlignmentFeedbackToken> {
        let _ = (view, previous_point, aligned_point, default_point);
        match self.absent {}
    }

    /// `AppKit.NSAlignmentFeedbackFilter.alignmentFeedbackTokenForHorizontalMovement(in:previousX:alignedX:defaultX:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "alignmentFeedbackTokenForHorizontalMovement(in:previousX:alignedX:defaultX:)"
        )
    )]
    pub fn alignment_feedback_token_for_horizontal_movement(
        &self,
        view: Option<&NsView>,
        previous_x: f64,
        aligned_x: f64,
        default_x: f64,
    ) -> Option<AnyNsAlignmentFeedbackToken> {
        let _ = (view, previous_x, aligned_x, default_x);
        match self.absent {}
    }

    /// `AppKit.NSAlignmentFeedbackFilter.alignmentFeedbackTokenForVerticalMovement(in:previousY:alignedY:defaultY:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "alignmentFeedbackTokenForVerticalMovement(in:previousY:alignedY:defaultY:)"
        )
    )]
    pub fn alignment_feedback_token_for_vertical_movement(
        &self,
        view: Option<&NsView>,
        previous_y: f64,
        aligned_y: f64,
        default_y: f64,
    ) -> Option<AnyNsAlignmentFeedbackToken> {
        let _ = (view, previous_y, aligned_y, default_y);
        match self.absent {}
    }

    /// `AppKit.NSAlignmentFeedbackFilter.performFeedback(_:performanceTime:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performFeedback(_:performanceTime:)")
    )]
    pub fn perform_feedback(
        &self,
        alignment_feedback_tokens: &[&AnyNsAlignmentFeedbackToken],
        performance_time: NsHapticFeedbackManagerPerformanceTime,
    ) {
        let _ = (alignment_feedback_tokens, performance_time);
        match self.absent {}
    }

    /// `AppKit.NSAlignmentFeedbackFilter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAlignmentFeedbackFilter {
        platform.never()
    }
}

/// `any AppKit.NSAlignmentFeedbackToken`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAlignmentFeedbackToken")
)]
pub struct AnyNsAlignmentFeedbackToken {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAlignmentFeedbackToken {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAlignmentFeedbackToken {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAlignmentFeedbackToken) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsAlignmentFeedbackToken {
    /// An object that conforms to `AppKit.NSAlignmentFeedbackToken` by `value`'s impl of `NsAlignmentFeedbackToken`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsAlignmentFeedbackToken>(
        main: MainThread,
        value: T,
    ) -> AnyNsAlignmentFeedbackToken {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSAlignmentFeedbackToken`, which a type conforms to through an adapter: `AnyNsAlignmentFeedbackToken::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSAlignmentFeedbackToken")
)]
pub trait NsAlignmentFeedbackToken: Sized + 'static {}

/// `any AppKit.NSAnimatablePropertyContainer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAnimatablePropertyContainer")
)]
pub struct AnyNsAnimatablePropertyContainer {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAnimatablePropertyContainer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAnimatablePropertyContainer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAnimatablePropertyContainer) -> bool {
        let _ = other;
        match self.absent {}
    }
}
