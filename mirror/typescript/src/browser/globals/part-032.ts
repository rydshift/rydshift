// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { SVGImageElement } from "./part-002.ts";
import type { Credential } from "./part-004.ts";
import type { EventTarget } from "./part-008.ts";
import type { DOMRectReadOnly } from "./part-013.ts";
import type { HTMLImageElement } from "./part-015.ts";
import type { HTMLMediaElement, HTMLVideoElement } from "./part-016.ts";
import type { HTMLCanvasElement, OffscreenCanvas } from "./part-018.ts";
import type { ImageBitmap, MessagePort } from "./part-021.ts";
import type { Worklet } from "./part-022.ts";
import type { MediaStream } from "./part-024.ts";
import type { AudioContext, AudioNode, AudioParam, AudioScheduledSourceNode, BaseAudioContext } from "./part-031.ts";
import type { AllAcceptedCredentialsOptions, AudioDataCopyToOptions, AudioDataInit, AudioDecoderConfig, AudioDecoderInit, AudioDecoderSupport, AudioEncoderConfig, AudioEncoderInit, AudioEncoderSupport, AudioNodeOptions, AudioSampleFormat, AudioWorkletNodeOptions, AuthenticationExtensionsClientOutputs } from "./part-040.ts";
import type { CodecState } from "./part-041.ts";
import type { CurrentUserDetailsOptions, DistanceModelType } from "./part-042.ts";
import type { EncodedAudioChunkInit, EncodedAudioChunkType, EncodedVideoChunkInit, EncodedVideoChunkType } from "./part-043.ts";
import type { IIRFilterOptions } from "./part-046.ts";
import type { MediaElementAudioSourceOptions, MediaStreamAudioSourceOptions, MediaStreamTrackAudioSourceOptions } from "./part-047.ts";
import type { OscillatorOptions, OscillatorType, OverSampleType, PannerOptions, PanningModelType } from "./part-049.ts";
import type { PeriodicWaveOptions, PlaneLayout, PublicKeyCredentialCreationOptions, PublicKeyCredentialCreationOptionsJSON, PublicKeyCredentialRequestOptions, PublicKeyCredentialRequestOptionsJSON } from "./part-050.ts";
import type { StereoPannerOptions } from "./part-053.ts";
import type { UnknownCredentialOptions, VideoColorPrimaries, VideoColorSpaceInit, VideoDecoderConfig, VideoDecoderInit, VideoDecoderSupport, VideoEncoderConfig, VideoEncoderEncodeOptions, VideoEncoderInit, VideoEncoderSupport, VideoFrameBufferInit, VideoFrameCopyToOptions } from "./part-054.ts";
import type { VideoFrameInit, VideoFrameMetadata, VideoMatrixCoefficients, VideoPixelFormat, VideoTransferCharacteristics, WaveShaperOptions } from "./part-055.ts";

export interface IIRFilterNode extends AudioNode {
	getFrequencyResponse(frequencyHz: unknown, magResponse: unknown, phaseResponse: unknown): void;
}

export interface IIRFilterNodeConstructor extends Function {
	new (context: BaseAudioContext, options: IIRFilterOptions): IIRFilterNode;
	readonly prototype: IIRFilterNode;
}

export interface MediaElementAudioSourceNode extends AudioNode {
	readonly mediaElement: HTMLMediaElement;
}

export interface MediaElementAudioSourceNodeConstructor extends Function {
	new (context: AudioContext, options: MediaElementAudioSourceOptions): MediaElementAudioSourceNode;
	readonly prototype: MediaElementAudioSourceNode;
}

export interface MediaStreamAudioDestinationNode extends AudioNode {
	readonly stream: MediaStream;
}

export interface MediaStreamAudioDestinationNodeConstructor extends Function {
	new (context: AudioContext, options?: AudioNodeOptions): MediaStreamAudioDestinationNode;
	readonly prototype: MediaStreamAudioDestinationNode;
}

export interface MediaStreamAudioSourceNode extends AudioNode {
	readonly mediaStream: MediaStream;
}

export interface MediaStreamAudioSourceNodeConstructor extends Function {
	new (context: AudioContext, options: MediaStreamAudioSourceOptions): MediaStreamAudioSourceNode;
	readonly prototype: MediaStreamAudioSourceNode;
}

export interface MediaStreamTrackAudioSourceNode extends AudioNode {

}

export interface MediaStreamTrackAudioSourceNodeConstructor extends Function {
	new (context: AudioContext, options: MediaStreamTrackAudioSourceOptions): MediaStreamTrackAudioSourceNode;
	readonly prototype: MediaStreamTrackAudioSourceNode;
}

export interface OscillatorNode extends AudioScheduledSourceNode {
	type: OscillatorType;
	readonly frequency: AudioParam;
	readonly detune: AudioParam;
	setPeriodicWave(periodicWave: PeriodicWave): void;
}

export interface OscillatorNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: OscillatorOptions): OscillatorNode;
	readonly prototype: OscillatorNode;
}

export interface PannerNode extends AudioNode {
	panningModel: PanningModelType;
	readonly positionX: AudioParam;
	readonly positionY: AudioParam;
	readonly positionZ: AudioParam;
	readonly orientationX: AudioParam;
	readonly orientationY: AudioParam;
	readonly orientationZ: AudioParam;
	distanceModel: DistanceModelType;
	refDistance: number;
	maxDistance: number;
	rolloffFactor: number;
	coneInnerAngle: number;
	coneOuterAngle: number;
	coneOuterGain: number;
	setPosition(x: number, y: number, z: number): void;
	setOrientation(x: number, y: number, z: number): void;
}

export interface PannerNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: PannerOptions): PannerNode;
	readonly prototype: PannerNode;
}

export interface PeriodicWave {

}

export interface PeriodicWaveConstructor extends Function {
	new (context: BaseAudioContext, options?: PeriodicWaveOptions): PeriodicWave;
	readonly prototype: PeriodicWave;
}

export interface ScriptProcessorNode extends AudioNode {
	onaudioprocess: unknown;
	readonly bufferSize: number;
}

export interface ScriptProcessorNodeConstructor extends Function {
	readonly prototype: ScriptProcessorNode;
}

export interface StereoPannerNode extends AudioNode {
	readonly pan: AudioParam;
}

export interface StereoPannerNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: StereoPannerOptions): StereoPannerNode;
	readonly prototype: StereoPannerNode;
}

export interface WaveShaperNode extends AudioNode {
	curve: unknown;
	oversample: OverSampleType;
}

export interface WaveShaperNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: WaveShaperOptions): WaveShaperNode;
	readonly prototype: WaveShaperNode;
}

export interface AudioWorklet extends Worklet {
	readonly port?: MessagePort;
}

export interface AudioWorkletConstructor extends Function {
	readonly prototype: AudioWorklet;
}

export interface AudioParamMap {
	readonly size: number;
	get(key: string): AudioParam | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, AudioParam]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<AudioParam>;
}

export interface AudioParamMapConstructor extends Function {
	readonly prototype: AudioParamMap;
}

export interface AudioWorkletNode extends AudioNode {
	readonly parameters: AudioParamMap;
	readonly port: MessagePort;
	onprocessorerror: unknown;
}

export interface AudioWorkletNodeConstructor extends Function {
	new (context: BaseAudioContext, name: string, options?: AudioWorkletNodeOptions): AudioWorkletNode;
	readonly prototype: AudioWorkletNode;
}

export interface AudioPlaybackStats {
	readonly underrunDuration: number;
	readonly underrunEvents: number;
	readonly totalDuration: number;
	readonly averageLatency: number;
	readonly minimumLatency: number;
	readonly maximumLatency: number;
	resetLatency(): void;
	toJSON(): unknown;
}

export interface AudioPlaybackStatsConstructor extends Function {
	readonly prototype: AudioPlaybackStats;
}

export interface PublicKeyCredential extends Credential {
	readonly rawId: ArrayBuffer;
	readonly response: AuthenticatorResponse;
	readonly authenticatorAttachment: string | null;
	getClientExtensionResults(): AuthenticationExtensionsClientOutputs;
	toJSON?(): unknown;
}

export interface PublicKeyCredentialConstructor extends Function {
	readonly prototype: PublicKeyCredential;
	isConditionalMediationAvailable(): Promise<boolean>;
	isUserVerifyingPlatformAuthenticatorAvailable(): Promise<boolean>;
	getClientCapabilities?(): Promise<Record<string, boolean>>;
	parseCreationOptionsFromJSON?(options: PublicKeyCredentialCreationOptionsJSON): PublicKeyCredentialCreationOptions;
	parseRequestOptionsFromJSON?(options: PublicKeyCredentialRequestOptionsJSON): PublicKeyCredentialRequestOptions;
	signalUnknownCredential?(options: UnknownCredentialOptions): Promise<void>;
	signalAllAcceptedCredentials?(options: AllAcceptedCredentialsOptions): Promise<void>;
	signalCurrentUserDetails?(options: CurrentUserDetailsOptions): Promise<void>;
}

export interface AuthenticatorResponse {
	readonly clientDataJSON: ArrayBuffer;
}

export interface AuthenticatorResponseConstructor extends Function {
	readonly prototype: AuthenticatorResponse;
}

export interface AuthenticatorAttestationResponse extends AuthenticatorResponse {
	readonly attestationObject: ArrayBuffer;
	getTransports(): Iterable<string>;
	getAuthenticatorData(): ArrayBuffer;
	getPublicKey(): ArrayBuffer | null;
	getPublicKeyAlgorithm(): number;
}

export interface AuthenticatorAttestationResponseConstructor extends Function {
	readonly prototype: AuthenticatorAttestationResponse;
}

export interface AuthenticatorAssertionResponse extends AuthenticatorResponse {
	readonly authenticatorData: ArrayBuffer;
	readonly signature: ArrayBuffer;
	readonly userHandle: ArrayBuffer | null;
}

export interface AuthenticatorAssertionResponseConstructor extends Function {
	readonly prototype: AuthenticatorAssertionResponse;
}

export interface AudioDecoder extends EventTarget {
	readonly state: CodecState;
	readonly decodeQueueSize: number;
	ondequeue?: unknown;
	configure(config: AudioDecoderConfig): void;
	decode(chunk: EncodedAudioChunk): void;
	flush(): Promise<void>;
	reset(): void;
	close(): void;
}

export interface AudioDecoderConstructor extends Function {
	new (init: AudioDecoderInit): AudioDecoder;
	readonly prototype: AudioDecoder;
	isConfigSupported(config: AudioDecoderConfig): Promise<AudioDecoderSupport>;
}

export interface VideoDecoder extends EventTarget {
	readonly state: CodecState;
	readonly decodeQueueSize: number;
	ondequeue?: unknown;
	configure(config: VideoDecoderConfig): void;
	decode(chunk: EncodedVideoChunk): void;
	flush(): Promise<void>;
	reset(): void;
	close(): void;
}

export interface VideoDecoderConstructor extends Function {
	new (init: VideoDecoderInit): VideoDecoder;
	readonly prototype: VideoDecoder;
	isConfigSupported(config: VideoDecoderConfig): Promise<VideoDecoderSupport>;
}

export interface AudioEncoder extends EventTarget {
	readonly state: CodecState;
	readonly encodeQueueSize: number;
	ondequeue?: unknown;
	configure(config: AudioEncoderConfig): void;
	encode(data: AudioData): void;
	flush(): Promise<void>;
	reset(): void;
	close(): void;
}

export interface AudioEncoderConstructor extends Function {
	new (init: AudioEncoderInit): AudioEncoder;
	readonly prototype: AudioEncoder;
	isConfigSupported(config: AudioEncoderConfig): Promise<AudioEncoderSupport>;
}

export interface VideoEncoder extends EventTarget {
	readonly state: CodecState;
	readonly encodeQueueSize: number;
	ondequeue?: unknown;
	configure(config: VideoEncoderConfig): void;
	encode(frame: VideoFrame, options?: VideoEncoderEncodeOptions): void;
	flush(): Promise<void>;
	reset(): void;
	close(): void;
}

export interface VideoEncoderConstructor extends Function {
	new (init: VideoEncoderInit): VideoEncoder;
	readonly prototype: VideoEncoder;
	isConfigSupported(config: VideoEncoderConfig): Promise<VideoEncoderSupport>;
}

export interface EncodedAudioChunk {
	readonly type: EncodedAudioChunkType;
	readonly timestamp: number;
	readonly duration: number | null;
	readonly byteLength: number;
	copyTo(destination: ArrayBufferLike | ArrayBufferView): void;
}

export interface EncodedAudioChunkConstructor extends Function {
	new (init: EncodedAudioChunkInit): EncodedAudioChunk;
	readonly prototype: EncodedAudioChunk;
}

export interface EncodedVideoChunk {
	readonly type: EncodedVideoChunkType;
	readonly timestamp: number;
	readonly duration: number | null;
	readonly byteLength: number;
	copyTo(destination: ArrayBufferLike | ArrayBufferView): void;
}

export interface EncodedVideoChunkConstructor extends Function {
	new (init: EncodedVideoChunkInit): EncodedVideoChunk;
	readonly prototype: EncodedVideoChunk;
}

export interface AudioData {
	readonly format: AudioSampleFormat | null;
	readonly sampleRate: number;
	readonly numberOfFrames: number;
	readonly numberOfChannels: number;
	readonly duration: number;
	readonly timestamp: number;
	allocationSize(options: AudioDataCopyToOptions): number;
	copyTo(destination: ArrayBufferLike | ArrayBufferView, options: AudioDataCopyToOptions): void;
	clone(): AudioData;
	close(): void;
}

export interface AudioDataConstructor extends Function {
	new (init: AudioDataInit): AudioData;
	readonly prototype: AudioData;
}

export interface VideoFrame {
	readonly format: VideoPixelFormat | null;
	readonly codedWidth: number;
	readonly codedHeight: number;
	readonly codedRect: DOMRectReadOnly | null;
	readonly visibleRect: DOMRectReadOnly | null;
	readonly rotation?: number;
	readonly flip?: boolean;
	readonly displayWidth: number;
	readonly displayHeight: number;
	readonly duration: number | null;
	readonly timestamp: number;
	readonly colorSpace: VideoColorSpace;
	metadata?(): VideoFrameMetadata;
	allocationSize(options?: VideoFrameCopyToOptions): number;
	copyTo(destination: ArrayBufferLike | ArrayBufferView, options?: VideoFrameCopyToOptions): Promise<Iterable<PlaneLayout>>;
	clone(): VideoFrame;
	close(): void;
}

export interface VideoFrameConstructor extends Function {
	new (image: HTMLImageElement | SVGImageElement | HTMLVideoElement | HTMLCanvasElement | ImageBitmap | OffscreenCanvas | VideoFrame, init?: VideoFrameInit): VideoFrame;
	new (data: ArrayBufferLike | ArrayBufferView, init: VideoFrameBufferInit): VideoFrame;
	readonly prototype: VideoFrame;
}

export interface VideoColorSpace {
	readonly primaries: VideoColorPrimaries | null;
	readonly transfer: VideoTransferCharacteristics | null;
	readonly matrix: VideoMatrixCoefficients | null;
	readonly fullRange: boolean | null;
	toJSON(): VideoColorSpaceInit;
}

export interface VideoColorSpaceConstructor extends Function {
	new (init?: VideoColorSpaceInit): VideoColorSpace;
	readonly prototype: VideoColorSpace;
}

