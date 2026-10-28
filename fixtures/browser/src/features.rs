//! Features not every engine ships: detected, and used through their token.

use rydshift::web::Error;
use rydshift::web::host::Detected;
use rydshift::web::sys::features;
use rydshift::web::sys::{
    EyeDropper, File, MediaDecodingConfiguration, MediaDecodingType, ShareData, VideoConfiguration,
    Window,
};

/// Shares a title where the engine can.
pub async fn share(window: &Window, title: &str) -> Result<bool, Error> {
    let Some(feature) = features::NavigatorShare::detect(window) else {
        return Ok(false);
    };
    let data = ShareData {
        title: Some(title.to_string()),
        ..ShareData::default()
    };
    window.navigator().share_with_data(feature, &data).await?;
    Ok(true)
}

/// A color picked with the eyedropper, where the engine has one.
pub async fn pick(window: &Window) -> Result<Option<String>, Error> {
    let Some(feature) = features::EyeDropper::detect(window) else {
        return Ok(None);
    };
    let picked = EyeDropper::new(window, feature).open().await?;
    Ok(picked.s_rgb_hex)
}

/// Shares a file and some text where the engine takes them in what it shares: members of a
/// dictionary only some engines read, each detected on the navigator and held with its token.
pub async fn share_file(window: &Window, file: File, text: &str) -> Result<bool, Error> {
    let navigator = window.navigator();
    let (Some(share), Some(files), Some(texts)) = (
        features::NavigatorShare::detect(window),
        features::ShareDataFiles::detect(&navigator),
        features::ShareDataText::detect(&navigator),
    ) else {
        return Ok(false);
    };
    let data = ShareData {
        files: Some(Detected::new(files, vec![file])),
        text: Some(Detected::new(texts, text.to_string())),
        ..ShareData::default()
    };
    navigator.share_with_data(share, &data).await?;
    Ok(true)
}

/// Whether the engine says it decodes a file of `content_type`, and whether the configuration it
/// answers with is for WebRTC: a value only some engines give, which comes with its token.
pub async fn decodes(window: &Window, content_type: &str) -> Result<(bool, bool), Error> {
    let configuration = MediaDecodingConfiguration {
        video: Some(VideoConfiguration {
            content_type: content_type.to_string(),
            width: 640,
            height: 480,
            bitrate: 10_000,
            framerate: 30.0,
            has_alpha_channel: None,
            hdr_metadata_type: None,
            color_gamut: None,
            transfer_function: None,
            scalability_mode: None,
            spatial_scalability: None,
        }),
        audio: None,
        type_: MediaDecodingType::File,
        key_system_configuration: None,
    };
    let info = window
        .navigator()
        .media_capabilities()
        .decoding_info(&configuration)
        .await?;
    let webrtc = info
        .configuration
        .is_some_and(|answered| matches!(answered.type_, MediaDecodingType::Webrtc(_)));
    Ok((info.supported, webrtc))
}
