// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { Element } from "./part-010.ts";
import type { RestrictionTarget } from "./part-011.ts";
import type { DOMPointReadOnly } from "./part-013.ts";
import type { DOMMatrixReadOnly, HTMLElement } from "./part-014.ts";
import type { HTMLCanvasElement } from "./part-018.ts";
import type { NotRestoredReasons } from "./part-021.ts";
import type { MediaStreamTrackAudioStats, MediaStreamTrackVideoStats } from "./part-023.ts";
import type { PerformanceResourceTiming } from "./part-026.ts";
import type { ReadableStream, WritableStream } from "./part-028.ts";
import type { DOMException } from "./part-035.ts";
import type { AudioOutputOptions } from "./part-040.ts";
import type { BitrateMode, BlobEventInit, CaptureHandle, CaptureHandleConfig, ConnectionType } from "./part-041.ts";
import type { DisplayMediaStreamOptions } from "./part-042.ts";
import type { EffectiveConnectionType } from "./part-043.ts";
import type { HTMLMediaStreamConstraints } from "./part-045.ts";
import type { MediaDeviceKind, MediaImage, MediaMetadataInit, MediaPositionState, MediaRecorderOptions, MediaSessionAction, MediaSessionPlaybackState, MediaStreamConstraints, MediaStreamTrackEventInit, MediaStreamTrackProcessorInit, MediaStreamTrackState, MediaTrackCapabilities } from "./part-047.ts";
import type { MediaTrackConstraintSet, MediaTrackConstraints, MediaTrackSettings, MediaTrackSupportedConstraints } from "./part-048.ts";
import type { NavigationTimingType } from "./part-049.ts";
import type { PerformanceTimingConfidenceValue } from "./part-050.ts";
import type { RecordingState } from "./part-052.ts";

export interface HTMLMicrophoneElement extends HTMLElement {
	readonly track: MediaStreamTrack | null;
	readonly error: DOMException | null;
	setConstraints(constraints?: MediaTrackConstraintSet): void;
	ontrack: unknown;
	onerror: unknown;
	oncancel: unknown;
}

export interface HTMLMicrophoneElementConstructor extends Function {
	readonly prototype: HTMLMicrophoneElement;
}

export interface HTMLUserMediaElement extends HTMLElement {
	readonly stream: MediaStream | null;
	readonly error: DOMException | null;
	setConstraints(constraints?: HTMLMediaStreamConstraints): void;
	onstream: unknown;
	onerror: unknown;
	oncancel: unknown;
}

export interface HTMLUserMediaElementConstructor extends Function {
	readonly prototype: HTMLUserMediaElement;
}

export interface CanvasCaptureMediaStreamTrack extends MediaStreamTrack {
	readonly canvas: HTMLCanvasElement;
	requestFrame(): void;
}

export interface CanvasCaptureMediaStreamTrackConstructor extends Function {
	readonly prototype: CanvasCaptureMediaStreamTrack;
}

export interface CropTarget {

}

export interface CropTargetConstructor extends Function {
	readonly prototype: CropTarget;
	fromElement(element: Element): Promise<CropTarget>;
}

export interface BrowserCaptureMediaStreamTrack extends Omit<MediaStreamTrack, "clone"> {
	cropTo?(cropTarget: CropTarget | null): Promise<void>;
	clone(): BrowserCaptureMediaStreamTrack;
	restrictTo?(RestrictionTarget: RestrictionTarget | null): Promise<void>;
}

export interface BrowserCaptureMediaStreamTrackConstructor extends Function {
	readonly prototype: BrowserCaptureMediaStreamTrack;
}

export interface MediaStream extends EventTarget {
	readonly id: string;
	getAudioTracks(): Iterable<MediaStreamTrack>;
	getVideoTracks(): Iterable<MediaStreamTrack>;
	getTracks(): Iterable<MediaStreamTrack>;
	getTrackById(trackId: string): MediaStreamTrack | null;
	addTrack(track: MediaStreamTrack): void;
	removeTrack(track: MediaStreamTrack): void;
	clone(): MediaStream;
	readonly active: boolean;
	onaddtrack: unknown;
	onremovetrack: unknown;
}

export interface MediaStreamConstructor extends Function {
	new (): MediaStream;
	new (stream: MediaStream): MediaStream;
	new (tracks: Iterable<MediaStreamTrack>): MediaStream;
	readonly prototype: MediaStream;
}

export interface MediaStreamTrack extends EventTarget {
	readonly kind: string;
	readonly id: string;
	readonly label: string;
	enabled: boolean;
	readonly muted?: boolean;
	onmute: unknown;
	onunmute: unknown;
	readonly readyState: MediaStreamTrackState;
	onended: unknown;
	clone(): MediaStreamTrack;
	stop(): void;
	getCapabilities?(): MediaTrackCapabilities;
	getConstraints(): MediaTrackConstraints;
	getSettings(): MediaTrackSettings;
	applyConstraints(constraints?: MediaTrackConstraints): Promise<void>;
	getCaptureHandle?(): CaptureHandle | null;
	oncapturehandlechange?: unknown;
	readonly stats?: MediaStreamTrackAudioStats | MediaStreamTrackVideoStats | null;
	onconfigurationchange?: unknown;
	contentHint?: string;
}

export interface MediaStreamTrackConstructor extends Function {
	readonly prototype: MediaStreamTrack;
}

export interface MediaStreamTrackEvent extends Event {
	readonly track: MediaStreamTrack;
}

export interface MediaStreamTrackEventConstructor extends Function {
	new (type: string, eventInitDict: MediaStreamTrackEventInit): MediaStreamTrackEvent;
	readonly prototype: MediaStreamTrackEvent;
}

export interface OverconstrainedError extends DOMException {
	readonly constraint?: string;
}

export interface OverconstrainedErrorConstructor extends Function {
	new (constraint: string, message?: string): OverconstrainedError;
	readonly prototype: OverconstrainedError;
}

export interface MediaDevices extends EventTarget {
	ondevicechange?: unknown;
	enumerateDevices(): Promise<Iterable<MediaDeviceInfo>>;
	selectAudioOutput?(options?: AudioOutputOptions): Promise<MediaDeviceInfo>;
	setCaptureHandleConfig?(config?: CaptureHandleConfig): void;
	getSupportedConstraints(): MediaTrackSupportedConstraints;
	getUserMedia(constraints?: MediaStreamConstraints): Promise<MediaStream>;
	getDisplayMedia?(options?: DisplayMediaStreamOptions): Promise<MediaStream>;
}

export interface MediaDevicesConstructor extends Function {
	readonly prototype: MediaDevices;
}

export interface MediaDeviceInfo {
	readonly deviceId: string;
	readonly kind: MediaDeviceKind;
	readonly label: string;
	readonly groupId: string;
	toJSON(): unknown;
}

export interface MediaDeviceInfoConstructor extends Function {
	readonly prototype: MediaDeviceInfo;
}

export interface InputDeviceInfo extends MediaDeviceInfo {
	getCapabilities?(): MediaTrackCapabilities;
}

export interface InputDeviceInfoConstructor extends Function {
	readonly prototype: InputDeviceInfo;
}

export interface MediaStreamTrackProcessor {
	readonly readable: ReadableStream;
}

export interface MediaStreamTrackProcessorConstructor extends Function {
	new (init: MediaStreamTrackProcessorInit): MediaStreamTrackProcessor;
	readonly prototype: MediaStreamTrackProcessor;
}

export interface VideoTrackGenerator {
	readonly writable: WritableStream;
	muted: boolean;
	readonly track: MediaStreamTrack;
}

export interface VideoTrackGeneratorConstructor extends Function {
	new (): VideoTrackGenerator;
	readonly prototype: VideoTrackGenerator;
}

export interface MediaSession {
	metadata: MediaMetadata | null;
	playbackState: MediaSessionPlaybackState;
	setActionHandler(action: MediaSessionAction, handler: Function | null): void;
	setPositionState?(state?: MediaPositionState): void;
	setMicrophoneActive?(active: boolean): Promise<void>;
	setCameraActive?(active: boolean): Promise<void>;
	setScreenshareActive?(active: boolean): Promise<void>;
}

export interface MediaSessionConstructor extends Function {
	readonly prototype: MediaSession;
}

export interface MediaMetadata {
	title: string;
	artist: string;
	album: string;
	artwork: Iterable<unknown>;
	readonly chapterInfo?: Iterable<ChapterInformation>;
}

export interface MediaMetadataConstructor extends Function {
	new (init?: MediaMetadataInit): MediaMetadata;
	readonly prototype: MediaMetadata;
}

export interface ChapterInformation {
	readonly title: string;
	readonly startTime: number;
	readonly artwork: Iterable<MediaImage>;
}

export interface ChapterInformationConstructor extends Function {
	readonly prototype: ChapterInformation;
}

export interface MediaRecorder extends EventTarget {
	readonly stream: MediaStream;
	readonly mimeType: string;
	readonly state: RecordingState;
	onstart: unknown;
	onstop: unknown;
	ondataavailable: unknown;
	onpause: unknown;
	onresume: unknown;
	onerror?: unknown;
	readonly videoBitsPerSecond: number;
	readonly audioBitsPerSecond: number;
	readonly audioBitrateMode?: BitrateMode;
	start(timeslice?: number): void;
	stop(): void;
	pause(): void;
	resume(): void;
	requestData(): void;
}

export interface MediaRecorderConstructor extends Function {
	new (stream: MediaStream, options?: MediaRecorderOptions): MediaRecorder;
	readonly prototype: MediaRecorder;
	isTypeSupported(type: string): boolean;
}

export interface BlobEvent extends Event {
	readonly data: Blob;
	readonly timecode?: number;
}

export interface BlobEventConstructor extends Function {
	new (type: string, eventInitDict: BlobEventInit): BlobEvent;
	readonly prototype: BlobEvent;
}

export interface HTMLModelElement extends HTMLElement {
	readonly ready: Promise<HTMLModelElement>;
	readonly boundingBoxCenter: DOMPointReadOnly;
	readonly boundingBoxExtents: DOMPointReadOnly;
	entityTransform: DOMMatrixReadOnly;
	environmentMap: string;
	readonly environmentMapReady: Promise<void>;
	stageMode: string;
}

export interface HTMLModelElementConstructor extends Function {
	readonly prototype: HTMLModelElement;
}

export interface PerformanceNavigationTiming extends PerformanceResourceTiming {
	readonly unloadEventStart: number;
	readonly unloadEventEnd: number;
	readonly domInteractive: number;
	readonly domContentLoadedEventStart: number;
	readonly domContentLoadedEventEnd: number;
	readonly domComplete: number;
	readonly loadEventStart: number;
	readonly loadEventEnd: number;
	readonly type: NavigationTimingType;
	readonly redirectCount: number;
	readonly criticalCHRestart?: number;
	readonly notRestoredReasons?: NotRestoredReasons | null;
	readonly confidence?: PerformanceTimingConfidence;
	toJSON(): unknown;
	readonly activationStart?: number;
}

export interface PerformanceNavigationTimingConstructor extends Function {
	readonly prototype: PerformanceNavigationTiming;
}

export interface PerformanceTimingConfidence {
	readonly randomizedTriggerRate: number;
	readonly value: PerformanceTimingConfidenceValue;
	toJSON(): unknown;
}

export interface PerformanceTimingConfidenceConstructor extends Function {
	readonly prototype: PerformanceTimingConfidence;
}

export interface PerformanceTiming {
	readonly navigationStart: number;
	readonly unloadEventStart: number;
	readonly unloadEventEnd: number;
	readonly redirectStart: number;
	readonly redirectEnd: number;
	readonly fetchStart: number;
	readonly domainLookupStart: number;
	readonly domainLookupEnd: number;
	readonly connectStart: number;
	readonly connectEnd: number;
	readonly secureConnectionStart?: number;
	readonly requestStart: number;
	readonly responseStart: number;
	readonly responseEnd: number;
	readonly domLoading: number;
	readonly domInteractive: number;
	readonly domContentLoadedEventStart: number;
	readonly domContentLoadedEventEnd: number;
	readonly domComplete: number;
	readonly loadEventStart: number;
	readonly loadEventEnd: number;
	toJSON?(): unknown;
}

export interface PerformanceTimingConstructor extends Function {
	readonly prototype: PerformanceTiming;
}

export interface PerformanceNavigation {
	readonly type: number;
	readonly redirectCount: number;
	toJSON?(): unknown;
}

export interface PerformanceNavigationConstructor extends Function {
	readonly prototype: PerformanceNavigation;
}

export interface NetworkInformation extends EventTarget {
	readonly type?: ConnectionType;
	readonly effectiveType: EffectiveConnectionType;
	readonly downlinkMax?: number;
	readonly downlink: number;
	readonly rtt: number;
	onchange: unknown;
	readonly saveData?: boolean;
}

export interface NetworkInformationConstructor extends Function {
	readonly prototype: NetworkInformation;
}

