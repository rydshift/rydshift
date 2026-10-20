// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { RTCCertificate, RTCDataChannel, RTCIceCandidate, RTCRtpReceiver, RTCRtpTransceiver } from "./part-010.ts";
import type { RTCError } from "./part-011.ts";
import type { URL } from "./part-038.ts";
import type { MediaStream, MediaStreamTrack } from "./part-039.ts";
import type { RTCBundlePolicy } from "./part-050.ts";
import type { ReadableStreamReaderMode } from "./part-052.ts";

export interface RTCConfiguration {
	iceServers?: Iterable<RTCIceServer>;
	iceTransportPolicy?: RTCIceTransportPolicy;
	bundlePolicy?: RTCBundlePolicy;
	rtcpMuxPolicy?: RTCRtcpMuxPolicy;
	certificates?: Iterable<RTCCertificate>;
	iceCandidatePoolSize?: number;
	peerIdentity?: string;
}

export interface RTCDTMFToneChangeEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	tone?: string;
}

export interface RTCDataChannelEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	channel: RTCDataChannel;
}

export interface RTCDataChannelInit {
	ordered?: boolean;
	maxPacketLifeTime?: number;
	maxRetransmits?: number;
	protocol?: string | URL;
	negotiated?: boolean;
	id?: number;
	priority?: RTCPriorityType;
}

export type RTCDataChannelState = "connecting" | "open" | "closing" | "closed";

export type RTCDegradationPreference = "maintain-framerate" | "maintain-resolution" | "balanced" | "maintain-framerate-and-resolution";

export interface RTCDtlsFingerprint {
	algorithm?: string;
	value?: string;
}

export type RTCDtlsTransportState = "new" | "connecting" | "connected" | "closed" | "failed";

export interface RTCEncodedAudioFrameMetadata {
	synchronizationSource?: number;
	payloadType?: number;
	contributingSources?: Iterable<number>;
	rtpTimestamp?: number;
	receiveTime?: number;
	captureTime?: number;
	senderCaptureTimeOffset?: number;
	mimeType?: string;
	sequenceNumber?: number;
	audioLevel?: number;
}

export interface RTCEncodedAudioFrameOptions {
	metadata?: RTCEncodedAudioFrameMetadata;
}

export interface RTCEncodedFrameMetadata {
	synchronizationSource?: number;
	payloadType?: number;
	contributingSources?: Iterable<number>;
	rtpTimestamp?: number;
	receiveTime?: number;
	captureTime?: number;
	senderCaptureTimeOffset?: number;
	mimeType?: string;
}

export interface RTCEncodedVideoFrameMetadata {
	synchronizationSource?: number;
	payloadType?: number;
	contributingSources?: Iterable<number>;
	rtpTimestamp?: number;
	receiveTime?: number;
	captureTime?: number;
	senderCaptureTimeOffset?: number;
	mimeType?: string;
	frameId?: number;
	dependencies?: Iterable<number>;
	width?: number;
	height?: number;
	spatialIndex?: number;
	temporalIndex?: number;
	timestamp?: number;
}

export interface RTCEncodedVideoFrameOptions {
	metadata?: RTCEncodedVideoFrameMetadata;
}

export type RTCErrorDetailType = "data-channel-failure" | "dtls-failure" | "fingerprint-failure" | "sctp-failure" | "sdp-syntax-error" | "hardware-encoder-not-available" | "hardware-encoder-error";

export interface RTCErrorEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	error: RTCError;
}

export interface RTCErrorInit {
	errorDetail: RTCErrorDetailType;
	sdpLineNumber?: number;
	sctpCauseCode?: number;
	receivedAlert?: number;
	sentAlert?: number;
	httpRequestStatusCode?: number;
}

export interface RTCIceCandidateInit {
	candidate?: string;
	sdpMid?: string | null;
	sdpMLineIndex?: number | null;
	usernameFragment?: string | null;
}

export type RTCIceCandidateType = "host" | "srflx" | "prflx" | "relay";

export type RTCIceComponent = "rtp" | "rtcp";

export type RTCIceConnectionState = "closed" | "failed" | "disconnected" | "new" | "checking" | "completed" | "connected";

export type RTCIceGathererState = "new" | "gathering" | "complete";

export type RTCIceGatheringState = "new" | "gathering" | "complete";

export interface RTCIceParameters {
	usernameFragment?: string;
	password?: string;
	iceLite?: boolean;
}

export type RTCIceProtocol = "udp" | "tcp";

export type RTCIceRole = "unknown" | "controlling" | "controlled";

export interface RTCIceServer {
	urls: string | Iterable<string>;
	username?: string;
	credential?: string;
}

export type RTCIceServerTransportProtocol = "udp" | "tcp" | "tls";

export type RTCIceTcpCandidateType = "active" | "passive" | "so";

export type RTCIceTransportPolicy = "relay" | "all";

export type RTCIceTransportState = "closed" | "failed" | "disconnected" | "new" | "checking" | "completed" | "connected";

export interface RTCIdentityProviderOptions {
	protocol?: string;
	usernameHint?: string;
	peerIdentity?: string;
}

export interface RTCLocalIceCandidateInit {
	candidate?: string;
	sdpMid?: string | null;
	sdpMLineIndex?: number | null;
	usernameFragment?: string | null;
	relayProtocol?: RTCIceServerTransportProtocol | null;
	url?: string | URL | null;
}

export interface RTCLocalSessionDescriptionInit {
	type?: RTCSdpType;
	sdp?: string;
}

export interface RTCOfferOptions {
	iceRestart?: boolean;
	offerToReceiveAudio?: boolean;
	offerToReceiveVideo?: boolean;
}

export interface RTCPeerConnectionIceErrorEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	address?: string | null;
	port?: number | null;
	url?: string | URL;
	errorCode: number;
	errorText?: string | URL;
}

export interface RTCPeerConnectionIceEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	candidate?: RTCIceCandidate | null;
	url?: string | URL | null;
}

export type RTCPeerConnectionState = "closed" | "failed" | "disconnected" | "new" | "connecting" | "connected";

export type RTCPriorityType = "very-low" | "low" | "medium" | "high";

export type RTCRtcpMuxPolicy = "require";

export interface RTCRtcpParameters {
	cname?: string;
	reducedSize?: boolean;
}

export interface RTCRtpCapabilities {
	codecs: Iterable<RTCRtpCodec>;
	headerExtensions: Iterable<RTCRtpHeaderExtensionCapability>;
}

export interface RTCRtpCodec {
	mimeType: string;
	clockRate: number;
	channels?: number;
	sdpFmtpLine?: string;
}

export interface RTCRtpCodecParameters {
	mimeType: string;
	clockRate: number;
	channels?: number;
	sdpFmtpLine?: string;
	payloadType: number;
}

export interface RTCRtpCodingParameters {
	rid?: string;
}

export interface RTCRtpContributingSource {
	timestamp: number;
	source: number;
	audioLevel?: number;
	rtpTimestamp: number;
}

export interface RTCRtpEncodingParameters {
	rid?: string;
	active?: boolean;
	codec?: RTCRtpCodec;
	maxBitrate?: number;
	maxFramerate?: number;
	scaleResolutionDownBy?: number;
	priority?: RTCPriorityType;
	networkPriority?: RTCPriorityType;
	scalabilityMode?: string;
}

export interface RTCRtpHeaderExtensionCapability {
	uri: string;
}

export interface RTCRtpHeaderExtensionParameters {
	uri: string;
	id: number;
	encrypted?: boolean;
}

export interface RTCRtpParameters {
	headerExtensions: Iterable<RTCRtpHeaderExtensionParameters>;
	rtcp: RTCRtcpParameters;
	codecs: Iterable<RTCRtpCodecParameters>;
}

export interface RTCRtpReceiveParameters {
	headerExtensions: Iterable<RTCRtpHeaderExtensionParameters>;
	rtcp: RTCRtcpParameters;
	codecs: Iterable<RTCRtpCodecParameters>;
}

export type RTCRtpScriptTransformType = "sframe";

export interface RTCRtpSendParameters {
	headerExtensions: Iterable<RTCRtpHeaderExtensionParameters>;
	rtcp: RTCRtcpParameters;
	codecs: Iterable<RTCRtpCodecParameters>;
	transactionId: string;
	encodings: Iterable<RTCRtpEncodingParameters>;
	degradationPreference?: RTCDegradationPreference;
}

export interface RTCRtpSynchronizationSource {
	timestamp: number;
	source: number;
	audioLevel?: number;
	rtpTimestamp: number;
}

export type RTCRtpTransceiverDirection = "sendrecv" | "sendonly" | "recvonly" | "inactive" | "stopped";

export interface RTCRtpTransceiverInit {
	direction?: RTCRtpTransceiverDirection;
	streams?: Iterable<MediaStream>;
	sendEncodings?: Iterable<RTCRtpEncodingParameters>;
}

export type RTCSctpTransportState = "connecting" | "connected" | "closed";

export type RTCSdpType = "offer" | "pranswer" | "answer" | "rollback";

export interface RTCSessionDescriptionInit {
	type: RTCSdpType;
	sdp?: string;
}

export interface RTCSetParameterOptions {

}

export type RTCSignalingState = "stable" | "have-local-offer" | "have-remote-offer" | "have-local-pranswer" | "have-remote-pranswer" | "closed";

export interface RTCTrackEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	receiver: RTCRtpReceiver;
	track: MediaStreamTrack;
	streams?: Iterable<MediaStream>;
	transceiver: RTCRtpTransceiver;
}

export interface ReadableStreamBYOBReaderReadOptions {
	min?: number;
}

export interface ReadableStreamGetReaderOptions {
	mode?: ReadableStreamReaderMode;
}

