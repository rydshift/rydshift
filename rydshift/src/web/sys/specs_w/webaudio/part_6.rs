// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl AudioNode {
    /// `AudioNode.connect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "connect", throws))]
    pub fn connect_with_audio_node(
        &self,
        destination_node: &AudioNode,
    ) -> Result<AudioNode, JsError> {
        let _ = destination_node;
        match self.absent {}
    }

    /// `AudioNode.connect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "connect", throws))]
    pub fn connect_with_audio_node_and_unsigned_long(
        &self,
        destination_node: &AudioNode,
        output: u32,
    ) -> Result<AudioNode, JsError> {
        let _ = (destination_node, output);
        match self.absent {}
    }

    /// `AudioNode.connect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "connect", throws))]
    pub fn connect_with_audio_node_and_unsigned_long_and_unsigned_long(
        &self,
        destination_node: &AudioNode,
        output: u32,
        input: u32,
    ) -> Result<AudioNode, JsError> {
        let _ = (destination_node, output, input);
        match self.absent {}
    }

    /// `AudioNode.connect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "connect", throws))]
    pub fn connect_with_audio_param(&self, destination_param: &AudioParam) -> Result<(), JsError> {
        let _ = destination_param;
        match self.absent {}
    }

    /// `AudioNode.connect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "connect", throws))]
    pub fn connect_with_audio_param_and_unsigned_long(
        &self,
        destination_param: &AudioParam,
        output: u32,
    ) -> Result<(), JsError> {
        let _ = (destination_param, output);
        match self.absent {}
    }

    /// `AudioNode.disconnect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect", throws))]
    pub fn disconnect(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `AudioNode.disconnect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect", throws))]
    pub fn disconnect_with_unsigned_long(&self, output: u32) -> Result<(), JsError> {
        let _ = output;
        match self.absent {}
    }

    /// `AudioNode.disconnect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect", throws))]
    pub fn disconnect_with_audio_node(&self, destination_node: &AudioNode) -> Result<(), JsError> {
        let _ = destination_node;
        match self.absent {}
    }

    /// `AudioNode.disconnect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect", throws))]
    pub fn disconnect_with_audio_node_and_unsigned_long(
        &self,
        destination_node: &AudioNode,
        output: u32,
    ) -> Result<(), JsError> {
        let _ = (destination_node, output);
        match self.absent {}
    }

    /// `AudioNode.disconnect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect", throws))]
    pub fn disconnect_with_audio_node_and_unsigned_long_and_unsigned_long(
        &self,
        destination_node: &AudioNode,
        output: u32,
        input: u32,
    ) -> Result<(), JsError> {
        let _ = (destination_node, output, input);
        match self.absent {}
    }
}

impl AudioNode {
    /// `AudioNode.disconnect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect", throws))]
    pub fn disconnect_with_audio_param(
        &self,
        destination_param: &AudioParam,
    ) -> Result<(), JsError> {
        let _ = destination_param;
        match self.absent {}
    }

    /// `AudioNode.disconnect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect", throws))]
    pub fn disconnect_with_audio_param_and_unsigned_long(
        &self,
        destination_param: &AudioParam,
        output: u32,
    ) -> Result<(), JsError> {
        let _ = (destination_param, output);
        match self.absent {}
    }

    /// `AudioNode.context`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "context"))]
    pub fn context(&self) -> BaseAudioContext {
        match self.absent {}
    }

    /// `AudioNode.numberOfInputs`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "numberOfInputs"))]
    pub fn number_of_inputs(&self) -> u32 {
        match self.absent {}
    }

    /// `AudioNode.numberOfOutputs`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "numberOfOutputs"))]
    pub fn number_of_outputs(&self) -> u32 {
        match self.absent {}
    }

    /// `AudioNode.channelCount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "channelCount"))]
    pub fn channel_count(&self) -> u32 {
        match self.absent {}
    }

    /// `AudioNode.channelCount`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "channelCount"))]
    pub fn set_channel_count(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `AudioNode.channelCountMode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "channelCountMode"))]
    pub fn channel_count_mode(&self) -> ChannelCountMode {
        match self.absent {}
    }

    /// `AudioNode.channelCountMode`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "channelCountMode"))]
    pub fn set_channel_count_mode(&self, value: ChannelCountMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AudioNode.channelInterpretation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "channelInterpretation"))]
    pub fn channel_interpretation(&self) -> ChannelInterpretation {
        match self.absent {}
    }
}

impl AudioNode {
    /// `AudioNode.channelInterpretation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "channelInterpretation"))]
    pub fn set_channel_interpretation(&self, value: ChannelInterpretation) {
        let _ = value;
        match self.absent {}
    }
}
