// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiEventAttribution {
    /// `UIKit.UIEventAttribution.sourceIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceIdentifier"))]
    pub fn source_identifier(&self) -> u8 {
        match self.absent {}
    }

    /// `UIKit.UIEventAttribution.destinationURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "destinationURL"))]
    pub fn destination_url(&self) -> Url {
        match self.absent {}
    }

    /// `UIKit.UIEventAttribution.reportEndpoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reportEndpoint"))]
    pub fn report_endpoint(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `UIKit.UIEventAttribution.sourceDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceDescription"))]
    pub fn source_description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIEventAttribution.purchaser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "purchaser"))]
    pub fn purchaser(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIEventAttribution.init(sourceIdentifier:destinationURL:sourceDescription:purchaser:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(sourceIdentifier:destinationURL:sourceDescription:purchaser:)"
        )
    )]
    pub fn with_source_identifier_destination_url_source_description_purchaser(
        main: MainThread,
        source_identifier: u8,
        destination_url: &Url,
        source_description: &str,
        purchaser: &str,
    ) -> UiEventAttribution {
        let _ = (
            source_identifier,
            destination_url,
            source_description,
            purchaser,
        );
        main.never()
    }
}

/// `UIKit.UIEventAttributionView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIEventAttributionView", main_actor)
)]
pub struct UiEventAttributionView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiEventAttributionView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiEventAttributionView {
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

    /// The value, where `object` is a `UIKit.UIEventAttributionView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiEventAttributionView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiEventAttributionView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiEventAttributionView {
    /// `UIKit.UIEventAttributionView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiEventAttributionView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIEventAttributionView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiEventAttributionView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIEventAttributionView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiEventAttributionView {
        main.never()
    }
}

/// `UIKit.UIEvent.ButtonMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIEvent.ButtonMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiEventButtonMask(pub isize);

impl std::ops::BitOr for UiEventButtonMask {
    type Output = UiEventButtonMask;

    fn bitor(self, other: UiEventButtonMask) -> UiEventButtonMask {
        UiEventButtonMask(self.0 | other.0)
    }
}

impl UiEventButtonMask {
    /// `UIKit.UIEvent.ButtonMask.primary`.
    pub const PRIMARY: UiEventButtonMask = UiEventButtonMask(1);

    /// `UIKit.UIEvent.ButtonMask.secondary`.
    pub const SECONDARY: UiEventButtonMask = UiEventButtonMask(2);
}

/// `UIKit.UIEvent.EventSubtype`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIEvent.EventSubtype"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiEventEventSubtype(pub isize);

impl UiEventEventSubtype {
    /// `UIKit.UIEvent.EventSubtype.none`.
    pub const NONE: UiEventEventSubtype = UiEventEventSubtype(0);

    /// `UIKit.UIEvent.EventSubtype.motionShake`.
    pub const MOTION_SHAKE: UiEventEventSubtype = UiEventEventSubtype(1);

    /// `UIKit.UIEvent.EventSubtype.remoteControlPlay`.
    pub const REMOTE_CONTROL_PLAY: UiEventEventSubtype = UiEventEventSubtype(100);

    /// `UIKit.UIEvent.EventSubtype.remoteControlPause`.
    pub const REMOTE_CONTROL_PAUSE: UiEventEventSubtype = UiEventEventSubtype(101);

    /// `UIKit.UIEvent.EventSubtype.remoteControlStop`.
    pub const REMOTE_CONTROL_STOP: UiEventEventSubtype = UiEventEventSubtype(102);

    /// `UIKit.UIEvent.EventSubtype.remoteControlTogglePlayPause`.
    pub const REMOTE_CONTROL_TOGGLE_PLAY_PAUSE: UiEventEventSubtype = UiEventEventSubtype(103);

    /// `UIKit.UIEvent.EventSubtype.remoteControlNextTrack`.
    pub const REMOTE_CONTROL_NEXT_TRACK: UiEventEventSubtype = UiEventEventSubtype(104);

    /// `UIKit.UIEvent.EventSubtype.remoteControlPreviousTrack`.
    pub const REMOTE_CONTROL_PREVIOUS_TRACK: UiEventEventSubtype = UiEventEventSubtype(105);

    /// `UIKit.UIEvent.EventSubtype.remoteControlBeginSeekingBackward`.
    pub const REMOTE_CONTROL_BEGIN_SEEKING_BACKWARD: UiEventEventSubtype = UiEventEventSubtype(106);

    /// `UIKit.UIEvent.EventSubtype.remoteControlEndSeekingBackward`.
    pub const REMOTE_CONTROL_END_SEEKING_BACKWARD: UiEventEventSubtype = UiEventEventSubtype(107);

    /// `UIKit.UIEvent.EventSubtype.remoteControlBeginSeekingForward`.
    pub const REMOTE_CONTROL_BEGIN_SEEKING_FORWARD: UiEventEventSubtype = UiEventEventSubtype(108);

    /// `UIKit.UIEvent.EventSubtype.remoteControlEndSeekingForward`.
    pub const REMOTE_CONTROL_END_SEEKING_FORWARD: UiEventEventSubtype = UiEventEventSubtype(109);
}

/// `UIKit.UIEvent.EventType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIEvent.EventType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiEventEventType(pub isize);
