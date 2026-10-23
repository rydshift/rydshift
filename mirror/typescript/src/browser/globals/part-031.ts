// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Credential } from "./part-004.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { HTMLMediaElement } from "./part-016.ts";
import type { MediaStream, MediaStreamTrack } from "./part-024.ts";
import type { AudioPlaybackStats, AudioWorklet, IIRFilterNode, MediaElementAudioSourceNode, MediaStreamAudioDestinationNode, MediaStreamAudioSourceNode, MediaStreamTrackAudioSourceNode, OscillatorNode, PannerNode, PeriodicWave, ScriptProcessorNode, StereoPannerNode, WaveShaperNode } from "./part-032.ts";
import type { AnalyserOptions, AudioBufferOptions, AudioBufferSourceOptions, AudioContextOptions, AudioContextState, AudioProcessingEventInit, AudioSinkOptions, AudioSinkType, AudioTimestamp, AutomationRate } from "./part-040.ts";
import type { BiquadFilterOptions, BiquadFilterType, ChannelCountMode, ChannelInterpretation, ChannelMergerOptions, ChannelSplitterOptions, ConstantSourceOptions } from "./part-041.ts";
import type { ConvolverOptions, DelayOptions } from "./part-042.ts";
import type { DynamicsCompressorOptions } from "./part-043.ts";
import type { GainOptions } from "./part-045.ts";
import type { LockMode } from "./part-047.ts";
import type { NDEFMakeReadOnlyOptions, NDEFMessageInit, NDEFReadingEventInit, NDEFRecordInit, NDEFScanOptions, NDEFWriteOptions } from "./part-048.ts";
import type { OfflineAudioCompletionEventInit, OfflineAudioContextOptions } from "./part-049.ts";
import type { PeriodicWaveConstraints } from "./part-050.ts";

export interface Lock {
	readonly name: string;
	readonly mode: LockMode;
}

export interface LockConstructor extends Function {
	readonly prototype: Lock;
}

export interface NDEFMessage {
	readonly records: Iterable<NDEFRecord>;
}

export interface NDEFMessageConstructor extends Function {
	new (messageInit: NDEFMessageInit): NDEFMessage;
	readonly prototype: NDEFMessage;
}

export interface NDEFRecord {
	readonly recordType: string;
	readonly mediaType: string | null;
	readonly id: string | null;
	readonly data: DataView | null;
	readonly encoding: string | null;
	readonly lang: string | null;
	toRecords(): Iterable<NDEFRecord> | null;
}

export interface NDEFRecordConstructor extends Function {
	new (recordInit: NDEFRecordInit): NDEFRecord;
	readonly prototype: NDEFRecord;
}

export interface NDEFReader extends EventTarget {
	onreading: unknown;
	onreadingerror: unknown;
	scan(options?: NDEFScanOptions): Promise<void>;
	write(message: string | ArrayBuffer | ArrayBufferView | NDEFMessageInit, options?: NDEFWriteOptions): Promise<void>;
	makeReadOnly?(options?: NDEFMakeReadOnlyOptions): Promise<void>;
}

export interface NDEFReaderConstructor extends Function {
	new (): NDEFReader;
	readonly prototype: NDEFReader;
}

export interface NDEFReadingEvent extends Event {
	readonly serialNumber: string;
	readonly message: NDEFMessage;
}

export interface NDEFReadingEventConstructor extends Function {
	new (type: string, readingEventInitDict: NDEFReadingEventInit): NDEFReadingEvent;
	readonly prototype: NDEFReadingEvent;
}

export interface OTPCredential extends Credential {
	readonly code: string;
}

export interface OTPCredentialConstructor extends Function {
	readonly prototype: OTPCredential;
}

export interface BaseAudioContext extends EventTarget {
	readonly destination: AudioDestinationNode;
	readonly sampleRate: number;
	readonly currentTime: number;
	readonly listener: AudioListener;
	readonly state: AudioContextState;
	readonly renderQuantumSize?: number;
	readonly audioWorklet: AudioWorklet;
	onstatechange: unknown;
	createAnalyser(): AnalyserNode;
	createBiquadFilter(): BiquadFilterNode;
	createBuffer(numberOfChannels: number, length: number, sampleRate: number): AudioBuffer;
	createBufferSource(): AudioBufferSourceNode;
	createChannelMerger(numberOfInputs?: number): ChannelMergerNode;
	createChannelSplitter(numberOfOutputs?: number): ChannelSplitterNode;
	createConstantSource(): ConstantSourceNode;
	createConvolver(): ConvolverNode;
	createDelay(maxDelayTime?: number): DelayNode;
	createDynamicsCompressor(): DynamicsCompressorNode;
	createGain(): GainNode;
	createIIRFilter(feedforward: Iterable<number>, feedback: Iterable<number>): IIRFilterNode;
	createOscillator(): OscillatorNode;
	createPanner(): PannerNode;
	createPeriodicWave(real: Iterable<number>, imag: Iterable<number>, constraints?: PeriodicWaveConstraints): PeriodicWave;
	createScriptProcessor(bufferSize?: number, numberOfInputChannels?: number, numberOfOutputChannels?: number): ScriptProcessorNode;
	createStereoPanner(): StereoPannerNode;
	createWaveShaper(): WaveShaperNode;
	decodeAudioData(audioData: unknown, successCallback?: Function | null, errorCallback?: Function | null): Promise<AudioBuffer>;
}

export interface BaseAudioContextConstructor extends Function {
	readonly prototype: BaseAudioContext;
}

export interface AudioContext extends BaseAudioContext {
	readonly baseLatency: number;
	readonly outputLatency?: number;
	readonly sinkId?: string | AudioSinkInfo;
	onsinkchange?: unknown;
	onerror?: unknown;
	readonly playbackStats?: AudioPlaybackStats;
	getOutputTimestamp(): AudioTimestamp;
	resume(): Promise<void>;
	suspend(): Promise<void>;
	close(): Promise<void>;
	setSinkId?(sinkId: string | AudioSinkOptions): Promise<void>;
	createMediaElementSource(mediaElement: HTMLMediaElement): MediaElementAudioSourceNode;
	createMediaStreamSource(mediaStream: MediaStream): MediaStreamAudioSourceNode;
	createMediaStreamTrackSource?(mediaStreamTrack: MediaStreamTrack): MediaStreamTrackAudioSourceNode;
	createMediaStreamDestination(): MediaStreamAudioDestinationNode;
}

export interface AudioContextConstructor extends Function {
	new (contextOptions?: AudioContextOptions): AudioContext;
	readonly prototype: AudioContext;
}

export interface AudioSinkInfo {
	readonly type: AudioSinkType;
}

export interface AudioSinkInfoConstructor extends Function {
	readonly prototype: AudioSinkInfo;
}

export interface OfflineAudioContext extends BaseAudioContext {
	startRendering(chunkSize?: number | null): Promise<AudioBuffer>;
	resume?(): Promise<void>;
	suspend?(suspendTime: number): Promise<void>;
	readonly length: number | null;
	oncomplete: unknown;
}

export interface OfflineAudioContextConstructor extends Function {
	new (contextOptions: OfflineAudioContextOptions): OfflineAudioContext;
	new (numberOfChannels: number, length: number, sampleRate: number): OfflineAudioContext;
	readonly prototype: OfflineAudioContext;
}

export interface OfflineAudioCompletionEvent extends Event {
	readonly renderedBuffer: AudioBuffer;
}

export interface OfflineAudioCompletionEventConstructor extends Function {
	new (type: string, eventInitDict: OfflineAudioCompletionEventInit): OfflineAudioCompletionEvent;
	readonly prototype: OfflineAudioCompletionEvent;
}

export interface AudioBuffer {
	readonly sampleRate: number;
	readonly length: number;
	readonly duration: number;
	readonly numberOfChannels: number;
	getChannelData(channel: number): unknown;
	copyFromChannel(destination: unknown, channelNumber: number, bufferOffset?: number): void;
	copyToChannel(source: unknown, channelNumber: number, bufferOffset?: number): void;
}

export interface AudioBufferConstructor extends Function {
	new (options: AudioBufferOptions): AudioBuffer;
	readonly prototype: AudioBuffer;
}

export interface AudioNode extends EventTarget {
	connect(destinationNode: AudioNode, output?: number, input?: number): AudioNode;
	connect(destinationParam: AudioParam, output?: number): void;
	disconnect(): void;
	disconnect(output: number): void;
	disconnect(destinationNode: AudioNode): void;
	disconnect(destinationNode: AudioNode, output: number): void;
	disconnect(destinationNode: AudioNode, output: number, input: number): void;
	disconnect(destinationParam: AudioParam): void;
	disconnect(destinationParam: AudioParam, output: number): void;
	readonly context: BaseAudioContext;
	readonly numberOfInputs: number;
	readonly numberOfOutputs: number;
	channelCount: number;
	channelCountMode: ChannelCountMode;
	channelInterpretation: ChannelInterpretation;
}

export interface AudioNodeConstructor extends Function {
	readonly prototype: AudioNode;
}

export interface AudioParam {
	value: number;
	automationRate?: AutomationRate;
	readonly defaultValue: number;
	readonly minValue: number;
	readonly maxValue: number;
	setValueAtTime(value: number, startTime: number): AudioParam;
	linearRampToValueAtTime?(value: number, endTime: number): AudioParam;
	exponentialRampToValueAtTime?(value: number, endTime: number): AudioParam;
	setTargetAtTime(target: number, startTime: number, timeConstant: number): AudioParam;
	setValueCurveAtTime(values: Iterable<number>, startTime: number, duration: number): AudioParam;
	cancelScheduledValues?(cancelTime: number): AudioParam;
	cancelAndHoldAtTime?(cancelTime: number): AudioParam;
}

export interface AudioParamConstructor extends Function {
	readonly prototype: AudioParam;
}

export interface AudioScheduledSourceNode extends AudioNode {
	onended: unknown;
	start(when?: number): void;
	stop(when?: number): void;
}

export interface AudioScheduledSourceNodeConstructor extends Function {
	readonly prototype: AudioScheduledSourceNode;
}

export interface AnalyserNode extends AudioNode {
	getFloatFrequencyData(array: unknown): void;
	getByteFrequencyData(array: Uint8Array): void;
	getFloatTimeDomainData(array: unknown): void;
	getByteTimeDomainData(array: Uint8Array): void;
	fftSize: number;
	readonly frequencyBinCount: number;
	minDecibels: number;
	maxDecibels: number;
	smoothingTimeConstant: number;
}

export interface AnalyserNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: AnalyserOptions): AnalyserNode;
	readonly prototype: AnalyserNode;
}

export interface AudioBufferSourceNode extends Omit<AudioScheduledSourceNode, "start"> {
	buffer: AudioBuffer | null;
	readonly playbackRate: AudioParam;
	readonly detune: AudioParam;
	loop: boolean;
	loopStart: number;
	loopEnd: number;
	start(when?: number, offset?: number, duration?: number): void;
}

export interface AudioBufferSourceNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: AudioBufferSourceOptions): AudioBufferSourceNode;
	readonly prototype: AudioBufferSourceNode;
}

export interface AudioDestinationNode extends AudioNode {
	readonly maxChannelCount: number;
}

export interface AudioDestinationNodeConstructor extends Function {
	readonly prototype: AudioDestinationNode;
}

export interface AudioListener {
	readonly positionX?: AudioParam;
	readonly positionY?: AudioParam;
	readonly positionZ?: AudioParam;
	readonly forwardX?: AudioParam;
	readonly forwardY?: AudioParam;
	readonly forwardZ?: AudioParam;
	readonly upX?: AudioParam;
	readonly upY?: AudioParam;
	readonly upZ?: AudioParam;
	setPosition(x: number, y: number, z: number): void;
	setOrientation(x: number, y: number, z: number, xUp: number, yUp: number, zUp: number): void;
}

export interface AudioListenerConstructor extends Function {
	readonly prototype: AudioListener;
}

export interface AudioProcessingEvent extends Event {
	readonly playbackTime: number;
	readonly inputBuffer: AudioBuffer;
	readonly outputBuffer: AudioBuffer;
}

export interface AudioProcessingEventConstructor extends Function {
	new (type: string, eventInitDict: AudioProcessingEventInit): AudioProcessingEvent;
	readonly prototype: AudioProcessingEvent;
}

export interface BiquadFilterNode extends AudioNode {
	type: BiquadFilterType;
	readonly frequency: AudioParam;
	readonly detune: AudioParam;
	readonly Q: AudioParam;
	readonly gain: AudioParam;
	getFrequencyResponse(frequencyHz: unknown, magResponse: unknown, phaseResponse: unknown): void;
}

export interface BiquadFilterNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: BiquadFilterOptions): BiquadFilterNode;
	readonly prototype: BiquadFilterNode;
}

export interface ChannelMergerNode extends AudioNode {

}

export interface ChannelMergerNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: ChannelMergerOptions): ChannelMergerNode;
	readonly prototype: ChannelMergerNode;
}

export interface ChannelSplitterNode extends AudioNode {

}

export interface ChannelSplitterNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: ChannelSplitterOptions): ChannelSplitterNode;
	readonly prototype: ChannelSplitterNode;
}

export interface ConstantSourceNode extends AudioScheduledSourceNode {
	readonly offset: AudioParam;
}

export interface ConstantSourceNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: ConstantSourceOptions): ConstantSourceNode;
	readonly prototype: ConstantSourceNode;
}

export interface ConvolverNode extends AudioNode {
	buffer: AudioBuffer | null;
	normalize: boolean;
}

export interface ConvolverNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: ConvolverOptions): ConvolverNode;
	readonly prototype: ConvolverNode;
}

export interface DelayNode extends AudioNode {
	readonly delayTime: AudioParam;
}

export interface DelayNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: DelayOptions): DelayNode;
	readonly prototype: DelayNode;
}

export interface DynamicsCompressorNode extends AudioNode {
	readonly threshold: AudioParam;
	readonly knee: AudioParam;
	readonly ratio: AudioParam;
	readonly reduction: number;
	readonly attack: AudioParam;
	readonly release: AudioParam;
}

export interface DynamicsCompressorNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: DynamicsCompressorOptions): DynamicsCompressorNode;
	readonly prototype: DynamicsCompressorNode;
}

export interface GainNode extends AudioNode {
	readonly gain: AudioParam;
}

export interface GainNodeConstructor extends Function {
	new (context: BaseAudioContext, options?: GainOptions): GainNode;
	readonly prototype: GainNode;
}

