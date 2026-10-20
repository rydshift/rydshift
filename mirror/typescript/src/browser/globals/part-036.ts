// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Event, EventTarget } from "./part-021.ts";
import type { HTMLMediaElement } from "./part-029.ts";
import type { MessagePort } from "./part-034.ts";
import type { AudioContext, BaseAudioContext, Worklet } from "./part-035.ts";
import type { AnalyserOptions, MediaStream } from "./part-039.ts";
import type { AudioBufferOptions, AudioBufferSourceOptions, AudioNodeOptions, AudioProcessingEventInit, AutomationRate } from "./part-040.ts";
import type { BiquadFilterOptions, BiquadFilterType, ChannelCountMode, ChannelInterpretation, ChannelMergerOptions, ChannelSplitterOptions, ConstantSourceOptions } from "./part-041.ts";
import type { ConvolverOptions, DelayOptions, DistanceModelType } from "./part-042.ts";
import type { DynamicsCompressorOptions } from "./part-043.ts";
import type { GainOptions, IIRFilterOptions } from "./part-045.ts";
import type { MediaElementAudioSourceOptions, MediaStreamAudioSourceOptions, MediaStreamTrackAudioSourceOptions } from "./part-047.ts";
import type { OfflineAudioCompletionEventInit, OfflineAudioContextOptions, OscillatorOptions, OscillatorType, OverSampleType, PannerOptions, PanningModelType, PeriodicWaveOptions } from "./part-049.ts";
import type { StereoPannerOptions } from "./part-053.ts";
import type { WaveShaperOptions } from "./part-054.ts";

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

