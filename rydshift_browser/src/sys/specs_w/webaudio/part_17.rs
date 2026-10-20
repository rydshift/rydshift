// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MediaElementAudioSourceNode {
    /// `new MediaElementAudioSourceNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "MediaElementAudioSourceNode"))]
    pub fn new(
        scope: &Window,
        context: &AudioContext,
        options: &MediaElementAudioSourceOptions,
    ) -> MediaElementAudioSourceNode {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `MediaElementAudioSourceNode.mediaElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "mediaElement"))]
    pub fn media_element(&self) -> HtmlMediaElement {
        match self.absent {}
    }
}

/// `MediaStreamAudioDestinationNode`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaStreamAudioDestinationNode).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift::host(interface = "MediaStreamAudioDestinationNode")
)]
pub struct MediaStreamAudioDestinationNode {
    pub(in crate::sys) parent: AudioNode,
}

impl std::ops::Deref for MediaStreamAudioDestinationNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for MediaStreamAudioDestinationNode {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaStreamAudioDestinationNode {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaStreamAudioDestinationNode {}

impl Handle for MediaStreamAudioDestinationNode {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaStreamAudioDestinationNode {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "MediaStreamAudioDestinationNode")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaStreamAudioDestinationNode {
    /// `new MediaStreamAudioDestinationNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "MediaStreamAudioDestinationNode")
    )]
    pub fn new(scope: &Window, context: &AudioContext) -> MediaStreamAudioDestinationNode {
        let _ = context;
        match scope.absent {}
    }

    /// `new MediaStreamAudioDestinationNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "MediaStreamAudioDestinationNode")
    )]
    pub fn new_with_options(
        scope: &Window,
        context: &AudioContext,
        options: &AudioNodeOptions,
    ) -> MediaStreamAudioDestinationNode {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `MediaStreamAudioDestinationNode.stream`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "stream"))]
    pub fn stream(&self) -> MediaStream {
        match self.absent {}
    }
}

/// `MediaStreamAudioSourceNode`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaStreamAudioSourceNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "MediaStreamAudioSourceNode"))]
pub struct MediaStreamAudioSourceNode {
    pub(in crate::sys) parent: AudioNode,
}

impl std::ops::Deref for MediaStreamAudioSourceNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for MediaStreamAudioSourceNode {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaStreamAudioSourceNode {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaStreamAudioSourceNode {}

impl Handle for MediaStreamAudioSourceNode {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaStreamAudioSourceNode {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaStreamAudioSourceNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaStreamAudioSourceNode {
    /// `new MediaStreamAudioSourceNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "MediaStreamAudioSourceNode", throws)
    )]
    pub fn new(
        scope: &Window,
        context: &AudioContext,
        options: &MediaStreamAudioSourceOptions,
    ) -> Result<MediaStreamAudioSourceNode, InvalidStateError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `MediaStreamAudioSourceNode.mediaStream`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "mediaStream"))]
    pub fn media_stream(&self) -> MediaStream {
        match self.absent {}
    }
}
