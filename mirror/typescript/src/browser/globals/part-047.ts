// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { MIDIPort } from "./part-009.ts";
import type { AbortSignal } from "./part-021.ts";
import type { MediaKeySystemAccess } from "./part-025.ts";
import type { HTMLMediaElement } from "./part-029.ts";
import type { MediaStream, MediaStreamTrack } from "./part-039.ts";
import type { AudioConfiguration } from "./part-040.ts";
import type { BitrateMode, ChapterInformationInit } from "./part-041.ts";
import type { DoubleRange } from "./part-042.ts";
import type { GetUserMediaSemantics } from "./part-045.ts";
import type { KeySystemTrackConfiguration } from "./part-046.ts";
import type { MediaTrackConstraints } from "./part-048.ts";
import type { ULongRange, VideoConfiguration } from "./part-054.ts";

export type LineAlignSetting = "start" | "center" | "end";

export interface LockInfo {
	name?: string;
	mode?: LockMode;
	clientId?: string;
}

export interface LockManagerSnapshot {
	held?: Iterable<LockInfo>;
	pending?: Iterable<LockInfo>;
}

export type LockMode = "shared" | "exclusive";

export interface LockOptions {
	mode?: LockMode;
	ifAvailable?: boolean;
	steal?: boolean;
	signal?: AbortSignal;
}

export type LoginStatus = "logged-in" | "logged-out";

export interface MIDIConnectionEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	port?: MIDIPort;
}

export interface MIDIMessageEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	data?: Uint8Array;
}

export interface MIDIOptions {
	sysex?: boolean;
	software?: boolean;
}

export type MIDIPortConnectionState = "open" | "closed" | "pending";

export type MIDIPortDeviceState = "disconnected" | "connected";

export type MIDIPortType = "input" | "output";

export interface MediaCapabilitiesDecodingInfo {
	supported: boolean;
	smooth: boolean;
	powerEfficient: boolean;
	keySystemAccess: MediaKeySystemAccess | null;
	configuration?: MediaDecodingConfiguration;
}

export interface MediaCapabilitiesEncodingInfo {
	supported: boolean;
	smooth: boolean;
	powerEfficient: boolean;
	configuration?: MediaEncodingConfiguration;
}

export interface MediaCapabilitiesInfo {
	supported: boolean;
	smooth: boolean;
	powerEfficient: boolean;
}

export interface MediaCapabilitiesKeySystemConfiguration {
	keySystem: string;
	initDataType?: string;
	distinctiveIdentifier?: MediaKeysRequirement;
	persistentState?: MediaKeysRequirement;
	sessionTypes?: Iterable<string>;
	audio?: KeySystemTrackConfiguration;
	video?: KeySystemTrackConfiguration;
}

export interface MediaConfiguration {
	video?: VideoConfiguration;
	audio?: AudioConfiguration;
}

export interface MediaDecodingConfiguration {
	video?: VideoConfiguration;
	audio?: AudioConfiguration;
	type: MediaDecodingType;
	keySystemConfiguration?: MediaCapabilitiesKeySystemConfiguration;
}

export type MediaDecodingType = "file" | "media-source" | "webrtc";

export type MediaDeviceKind = "audioinput" | "audiooutput" | "videoinput";

export interface MediaEffectInfo {
	enabled: boolean;
}

export interface MediaElementAudioSourceOptions {
	mediaElement: HTMLMediaElement;
}

export interface MediaEncodingConfiguration {
	video?: VideoConfiguration;
	audio?: AudioConfiguration;
	type: MediaEncodingType;
}

export type MediaEncodingType = "record" | "webrtc";

export interface MediaEncryptedEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	initDataType?: string;
	initData?: unknown;
}

export interface MediaImage {
	src: string;
	sizes?: string;
	type?: string;
}

export interface MediaKeyMessageEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	messageType: MediaKeyMessageType;
	message: unknown;
}

export type MediaKeyMessageType = "license-request" | "license-renewal" | "license-release" | "individualization-request";

export type MediaKeySessionClosedReason = "internal-error" | "closed-by-application" | "release-acknowledged" | "hardware-context-reset" | "resource-evicted";

export type MediaKeySessionType = "temporary" | "persistent-license";

export type MediaKeyStatus = "usable" | "expired" | "released" | "output-restricted" | "output-downscaled" | "usable-in-future" | "status-pending" | "internal-error";

export interface MediaKeySystemConfiguration {
	label?: string;
	initDataTypes?: Iterable<string>;
	audioCapabilities?: Iterable<MediaKeySystemMediaCapability>;
	videoCapabilities?: Iterable<MediaKeySystemMediaCapability>;
	distinctiveIdentifier?: MediaKeysRequirement;
	persistentState?: MediaKeysRequirement;
	sessionTypes?: Iterable<string>;
}

export interface MediaKeySystemMediaCapability {
	contentType?: string;
	encryptionScheme?: string | null;
	robustness?: string;
}

export interface MediaKeysPolicy {
	minHdcpVersion?: string;
}

export type MediaKeysRequirement = "required" | "optional" | "not-allowed";

export interface MediaMetadataInit {
	title?: string;
	artist?: string;
	album?: string;
	artwork?: Iterable<MediaImage>;
	chapterInfo?: Iterable<ChapterInformationInit>;
}

export interface MediaPositionState {
	duration?: number;
	playbackRate?: number;
	position?: number;
}

export interface MediaQueryListEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	media?: string;
	matches?: boolean;
}

export interface MediaRecorderOptions {
	mimeType?: string;
	audioBitsPerSecond?: number;
	videoBitsPerSecond?: number;
	bitsPerSecond?: number;
	audioBitrateMode?: BitrateMode;
	videoKeyFrameIntervalDuration?: number;
	videoKeyFrameIntervalCount?: number;
}

export type MediaSessionAction = "play" | "pause" | "seekbackward" | "seekforward" | "previoustrack" | "nexttrack" | "skipad" | "stop" | "seekto" | "togglemicrophone" | "togglecamera" | "togglescreenshare" | "hangup" | "previousslide" | "nextslide" | "enterpictureinpicture" | "voiceactivity";

export type MediaSessionPlaybackState = "none" | "paused" | "playing";

export interface MediaSettingsRange {
	max?: number;
	min?: number;
	step?: number;
}

export interface MediaStreamAudioSourceOptions {
	mediaStream: MediaStream;
}

export interface MediaStreamConstraints {
	video?: boolean | MediaTrackConstraints;
	audio?: boolean | MediaTrackConstraints;
	preferCurrentTab?: boolean;
	semantics?: GetUserMediaSemantics;
	peerIdentity?: string;
}

export interface MediaStreamTrackAudioSourceOptions {
	mediaStreamTrack: MediaStreamTrack;
}

export interface MediaStreamTrackEventInit {
	bubbles?: boolean;
	cancelable?: boolean;
	composed?: boolean;
	track: MediaStreamTrack;
}

export interface MediaStreamTrackProcessorInit {
	maxBufferSize?: number;
}

export type MediaStreamTrackState = "live" | "ended";

export interface MediaTrackCapabilities {
	width?: ULongRange;
	height?: ULongRange;
	aspectRatio?: DoubleRange;
	frameRate?: DoubleRange;
	facingMode?: Iterable<string>;
	resizeMode?: Iterable<string>;
	sampleRate?: ULongRange;
	sampleSize?: ULongRange;
	echoCancellation?: Iterable<boolean | string>;
	autoGainControl?: Iterable<boolean>;
	noiseSuppression?: Iterable<boolean>;
	latency?: DoubleRange;
	channelCount?: ULongRange;
	deviceId?: string;
	groupId?: string;
	backgroundBlur?: Iterable<boolean>;
	whiteBalanceMode?: Iterable<string>;
	exposureMode?: Iterable<string>;
	focusMode?: Iterable<string>;
	exposureCompensation?: MediaSettingsRange;
	exposureTime?: MediaSettingsRange;
	colorTemperature?: MediaSettingsRange;
	iso?: MediaSettingsRange;
	brightness?: MediaSettingsRange;
	contrast?: MediaSettingsRange;
	saturation?: MediaSettingsRange;
	sharpness?: MediaSettingsRange;
	focusDistance?: MediaSettingsRange;
	pan?: MediaSettingsRange;
	tilt?: MediaSettingsRange;
	zoom?: MediaSettingsRange;
	torch?: Iterable<boolean>;
	powerEfficient?: Iterable<boolean>;
	powerEfficientPixelFormat?: Iterable<boolean>;
	gestureReactions?: Iterable<boolean>;
	faceFraming?: Iterable<boolean>;
	eyeGazeCorrection?: Iterable<boolean>;
	voiceIsolation?: Iterable<boolean>;
	humanFaceDetectionMode?: Iterable<string>;
	backgroundSegmentationMask?: Iterable<boolean>;
	displaySurface?: string;
	logicalSurface?: boolean;
	cursor?: Iterable<string>;
}

export interface MediaTrackConstraintSet {
	width?: unknown;
	height?: unknown;
	aspectRatio?: unknown;
	frameRate?: unknown;
	facingMode?: unknown;
	resizeMode?: unknown;
	sampleRate?: unknown;
	sampleSize?: unknown;
	echoCancellation?: unknown;
	autoGainControl?: unknown;
	noiseSuppression?: unknown;
	latency?: unknown;
	channelCount?: unknown;
	deviceId?: unknown;
	groupId?: unknown;
	backgroundBlur?: unknown;
	whiteBalanceMode?: unknown;
	exposureMode?: unknown;
	focusMode?: unknown;
	pointsOfInterest?: unknown;
	exposureCompensation?: unknown;
	exposureTime?: unknown;
	colorTemperature?: unknown;
	iso?: unknown;
	brightness?: unknown;
	contrast?: unknown;
	saturation?: unknown;
	sharpness?: unknown;
	focusDistance?: unknown;
	pan?: unknown;
	tilt?: unknown;
	zoom?: unknown;
	torch?: unknown;
	gestureReactions?: unknown;
	faceFraming?: unknown;
	eyeGazeCorrection?: unknown;
	voiceIsolation?: unknown;
	humanFaceDetectionMode?: unknown;
	backgroundSegmentationMask?: unknown;
	displaySurface?: unknown;
	logicalSurface?: unknown;
	cursor?: unknown;
	restrictOwnAudio?: unknown;
	suppressLocalAudioPlayback?: unknown;
}

