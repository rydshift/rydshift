// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl BaseAudioContext {
    /// `BaseAudioContext.createDelay`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createDelay", throws))]
    pub fn create_delay_with_max_delay_time(
        &self,
        max_delay_time: f64,
    ) -> Result<DelayNode, JsError> {
        let _ = max_delay_time;
        match self.absent {}
    }

    /// `BaseAudioContext.createDynamicsCompressor`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createDynamicsCompressor", throws)
    )]
    pub fn create_dynamics_compressor(&self) -> Result<DynamicsCompressorNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.createGain`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createGain", throws))]
    pub fn create_gain(&self) -> Result<GainNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.createIIRFilter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createIIRFilter", throws))]
    pub fn create_iir_filter(
        &self,
        feedforward: &[f64],
        feedback: &[f64],
    ) -> Result<IirFilterNode, JsError> {
        let _ = (feedforward, feedback);
        match self.absent {}
    }

    /// `BaseAudioContext.createOscillator`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createOscillator", throws))]
    pub fn create_oscillator(&self) -> Result<OscillatorNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.createPanner`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createPanner", throws))]
    pub fn create_panner(&self) -> Result<PannerNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.createPeriodicWave`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createPeriodicWave", throws))]
    pub fn create_periodic_wave(
        &self,
        real: &[f32],
        imag: &[f32],
    ) -> Result<PeriodicWave, JsError> {
        let _ = (real, imag);
        match self.absent {}
    }

    /// `BaseAudioContext.createPeriodicWave`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createPeriodicWave", throws))]
    pub fn create_periodic_wave_with_constraints(
        &self,
        real: &[f32],
        imag: &[f32],
        constraints: &PeriodicWaveConstraints,
    ) -> Result<PeriodicWave, JsError> {
        let _ = (real, imag, constraints);
        match self.absent {}
    }

    /// `BaseAudioContext.createScriptProcessor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.BaseAudioContext.createScriptProcessor`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createScriptProcessor", throws))]
    pub fn create_script_processor(&self) -> Result<ScriptProcessorNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.createScriptProcessor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.BaseAudioContext.createScriptProcessor`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createScriptProcessor", throws))]
    pub fn create_script_processor_with_buffer_size(
        &self,
        buffer_size: u32,
    ) -> Result<ScriptProcessorNode, JsError> {
        let _ = buffer_size;
        match self.absent {}
    }
}

impl BaseAudioContext {
    /// `BaseAudioContext.createScriptProcessor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.BaseAudioContext.createScriptProcessor`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createScriptProcessor", throws))]
    pub fn create_script_processor_with_buffer_size_and_number_of_input_channels(
        &self,
        buffer_size: u32,
        number_of_input_channels: u32,
    ) -> Result<ScriptProcessorNode, JsError> {
        let _ = (buffer_size, number_of_input_channels);
        match self.absent {}
    }

    /// `BaseAudioContext.createScriptProcessor`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.BaseAudioContext.createScriptProcessor`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createScriptProcessor", throws))]
    pub fn create_script_processor_with_buffer_size_and_number_of_input_channels_and_number_of_output_channels(
        &self,
        buffer_size: u32,
        number_of_input_channels: u32,
        number_of_output_channels: u32,
    ) -> Result<ScriptProcessorNode, JsError> {
        let _ = (
            buffer_size,
            number_of_input_channels,
            number_of_output_channels,
        );
        match self.absent {}
    }

    /// `BaseAudioContext.createStereoPanner`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createStereoPanner", throws))]
    pub fn create_stereo_panner(&self) -> Result<StereoPannerNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.createWaveShaper`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createWaveShaper", throws))]
    pub fn create_wave_shaper(&self) -> Result<WaveShaperNode, JsError> {
        match self.absent {}
    }

    /// `BaseAudioContext.decodeAudioData`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "decodeAudioData", throws, promise)
    )]
    pub fn decode_audio_data(
        &self,
        audio_data: &JsValue,
    ) -> Promised<Result<AudioBuffer, JsError>> {
        let _ = audio_data;
        match self.absent {}
    }

    /// `BaseAudioContext.decodeAudioData`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "decodeAudioData", throws, promise)
    )]
    pub fn decode_audio_data_with_success_callback(
        &self,
        audio_data: &JsValue,
        success_callback: Option<&JsFunction>,
    ) -> Promised<Result<AudioBuffer, JsError>> {
        let _ = (audio_data, success_callback);
        match self.absent {}
    }

    /// `BaseAudioContext.decodeAudioData`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "decodeAudioData", throws, promise)
    )]
    pub fn decode_audio_data_with_success_callback_and_error_callback(
        &self,
        audio_data: &JsValue,
        success_callback: Option<&JsFunction>,
        error_callback: Option<&JsFunction>,
    ) -> Promised<Result<AudioBuffer, JsError>> {
        let _ = (audio_data, success_callback, error_callback);
        match self.absent {}
    }
}
