// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { GPU, LockManager } from "./part-001.ts";
import type { TrustedScriptURL } from "./part-005.ts";
import type { MediaCapabilities, Permissions, Serial } from "./part-007.ts";
import type { CSSGroupingRule } from "./part-008.ts";
import type { Event, EventTarget, NetworkInformation } from "./part-021.ts";
import type { Document } from "./part-022.ts";
import type { ExtendableEvent, HID, ServiceWorkerContainer } from "./part-025.ts";
import type { StorageBucketManager, StorageManager } from "./part-026.ts";
import type { HTMLElement } from "./part-028.ts";
import type { HTMLMediaElement } from "./part-029.ts";
import type { MessagePort, WorkerGlobalScope } from "./part-034.ts";
import type { AnalyserNode, AudioBuffer, AudioBufferSourceNode, AudioDestinationNode, AudioListener, AudioWorklet, BiquadFilterNode, ChannelMergerNode, ChannelSplitterNode, ConstantSourceNode, ConvolverNode, DelayNode, DynamicsCompressorNode, GainNode, IIRFilterNode, MediaElementAudioSourceNode, MediaStreamAudioDestinationNode, MediaStreamAudioSourceNode, MediaStreamTrackAudioSourceNode, OscillatorNode, PannerNode, PeriodicWave, ScriptProcessorNode, StereoPannerNode, WaveShaperNode } from "./part-036.ts";
import type { AudioPlaybackStats, NavigatorUAData } from "./part-037.ts";
import type { URL } from "./part-038.ts";
import type { MediaStream, MediaStreamTrack } from "./part-039.ts";
import type { AudioContextOptions, AudioContextState, AudioSinkOptions, AudioSinkType, AudioTimestamp } from "./part-040.ts";
import type { NotificationAction, NotificationDirection, NotificationEventInit } from "./part-048.ts";
import type { NotificationOptions, NotificationPermission, PeriodicWaveConstraints } from "./part-049.ts";
import type { SharedWorkerOptions, StorageEventInit, StructuredSerializeOptions } from "./part-053.ts";
import type { WorkerOptions, WorkletOptions } from "./part-055.ts";

export interface DedicatedWorkerGlobalScope extends WorkerGlobalScope {
	readonly name: string;
	postMessage(message: unknown, transfer: Iterable<unknown>): void;
	postMessage(message: unknown, options?: StructuredSerializeOptions): void;
	close(): void;
	onrtctransform?: unknown;
	requestAnimationFrame(callback: Function): number;
	cancelAnimationFrame(handle: number): void;
	onmessage: unknown;
	onmessageerror: unknown;
}

export interface DedicatedWorkerGlobalScopeConstructor extends Function {
	readonly prototype: DedicatedWorkerGlobalScope;
}

export interface SharedWorkerGlobalScope extends WorkerGlobalScope {
	readonly name: string;
	close(): void;
	onconnect: unknown;
}

export interface SharedWorkerGlobalScopeConstructor extends Function {
	readonly prototype: SharedWorkerGlobalScope;
}

export interface Worker extends EventTarget {
	terminate(): void;
	postMessage(message: unknown, transfer: Iterable<unknown>): void;
	postMessage(message: unknown, options?: StructuredSerializeOptions): void;
	onerror: unknown;
	onmessage: unknown;
	onmessageerror?: unknown;
}

export interface WorkerConstructor extends Function {
	new (scriptURL: TrustedScriptURL | string | URL, options?: WorkerOptions): Worker;
	readonly prototype: Worker;
}

export interface SharedWorker extends EventTarget {
	readonly port: MessagePort;
	onerror: unknown;
}

export interface SharedWorkerConstructor extends Function {
	new (scriptURL: TrustedScriptURL | string | URL, options?: string | SharedWorkerOptions): SharedWorker;
	readonly prototype: SharedWorker;
}

export interface WorkerNavigator {
	readonly mediaCapabilities: MediaCapabilities;
	readonly serial?: Serial;
	readonly permissions?: Permissions;
	readonly serviceWorker?: ServiceWorkerContainer;
	readonly hid?: HID;
	readonly locks: LockManager;
	readonly gpu?: GPU;
	readonly globalPrivacyControl?: boolean;
	readonly connection?: NetworkInformation;
	readonly deviceMemory?: number;
	readonly storage: StorageManager;
	readonly storageBuckets?: StorageBucketManager;
	readonly appCodeName: string;
	readonly appName: string;
	readonly appVersion: string;
	readonly platform: string;
	readonly product: string;
	readonly userAgent: string;
	readonly language: string;
	readonly languages: Iterable<string>;
	readonly onLine: boolean;
	readonly hardwareConcurrency: number;
	readonly userAgentData?: NavigatorUAData;
}

export interface WorkerNavigatorConstructor extends Function {
	readonly prototype: WorkerNavigator;
}

export interface WorkerLocation {
	readonly href: string;
	readonly origin: string;
	readonly protocol: string;
	readonly host: string;
	readonly hostname: string;
	readonly port: string;
	readonly pathname: string;
	readonly search: string;
	readonly hash: string;
}

export interface WorkerLocationConstructor extends Function {
	readonly prototype: WorkerLocation;
}

export interface Worklet {
	addModule(moduleURL: string | URL, options?: WorkletOptions): Promise<void>;
}

export interface WorkletConstructor extends Function {
	readonly prototype: Worklet;
}

export interface Storage {
	readonly length: number;
	key(index: number): string | null;
	getItem(key: string): string | null;
	setItem(key: string, value: string): void;
	removeItem(key: string): void;
	clear(): void;
}

export interface StorageConstructor extends Function {
	readonly prototype: Storage;
}

export interface StorageEvent extends Event {
	readonly key: string | null;
	readonly oldValue: string | null;
	readonly newValue: string | null;
	readonly url: string;
	readonly storageArea: Storage | null;
	initStorageEvent?(type: string, bubbles?: boolean, cancelable?: boolean, key?: string | null, oldValue?: string | null, newValue?: string | null, url?: string | URL, storageArea?: Storage | null): void;
}

export interface StorageEventConstructor extends Function {
	new (type: string, eventInitDict?: StorageEventInit): StorageEvent;
	readonly prototype: StorageEvent;
}

export interface HTMLMarqueeElement extends HTMLElement {
	behavior?: string;
	bgColor?: string;
	direction?: string;
	height?: string;
	hspace?: number;
	loop?: number;
	scrollAmount?: number;
	scrollDelay?: number;
	trueSpeed?: boolean;
	vspace?: number;
	width?: string;
	start(): void;
	stop(): void;
}

export interface HTMLMarqueeElementConstructor extends Function {
	readonly prototype: HTMLMarqueeElement;
}

export interface HTMLFrameSetElement extends HTMLElement {
	cols: string;
	rows: string;
	onafterprint: unknown;
	onbeforeprint: unknown;
	onbeforeunload?: unknown;
	onhashchange: unknown;
	onlanguagechange: unknown;
	onmessage: unknown;
	onmessageerror: unknown;
	onoffline: unknown;
	ononline: unknown;
	onpagehide: unknown;
	onpagereveal?: unknown;
	onpageshow: unknown;
	onpageswap?: unknown;
	onpopstate: unknown;
	onrejectionhandled: unknown;
	onstorage: unknown;
	onunhandledrejection: unknown;
	onunload: unknown;
	ongamepadconnected?: unknown;
	ongamepaddisconnected?: unknown;
}

export interface HTMLFrameSetElementConstructor extends Function {
	readonly prototype: HTMLFrameSetElement;
}

export interface HTMLFrameElement extends HTMLElement {
	name: string;
	scrolling: string;
	src: string;
	frameBorder: string;
	longDesc: string;
	noResize: boolean;
	readonly contentDocument: Document | null;
	marginHeight: string;
	marginWidth: string;
}

export interface HTMLFrameElementConstructor extends Function {
	readonly prototype: HTMLFrameElement;
}

export interface HTMLDirectoryElement extends HTMLElement {
	compact: boolean;
}

export interface HTMLDirectoryElementConstructor extends Function {
	readonly prototype: HTMLDirectoryElement;
}

export interface HTMLFontElement extends HTMLElement {
	color: string;
	face: string;
	size: string;
}

export interface HTMLFontElementConstructor extends Function {
	readonly prototype: HTMLFontElement;
}

export interface HTMLParamElement extends HTMLElement {
	name: string;
	value: string;
	type: string;
	valueType: string;
}

export interface HTMLParamElementConstructor extends Function {
	readonly prototype: HTMLParamElement;
}

export interface External {
	AddSearchProvider(): void;
	IsSearchProviderInstalled?(): void;
}

export interface ExternalConstructor extends Function {
	readonly prototype: External;
}

export interface Notification extends EventTarget {
	onclick: unknown;
	onshow: unknown;
	onerror: unknown;
	onclose: unknown;
	readonly title?: string;
	readonly dir?: NotificationDirection;
	readonly lang?: string;
	readonly body?: string;
	readonly navigate?: string;
	readonly tag?: string;
	readonly image?: string;
	readonly icon?: string;
	readonly badge?: string;
	readonly vibrate?: Iterable<number>;
	readonly timestamp?: number;
	readonly renotify?: boolean;
	readonly silent?: boolean | null;
	readonly requireInteraction?: boolean;
	readonly data?: unknown;
	readonly actions?: Iterable<NotificationAction>;
	close(): void;
}

export interface NotificationConstructor extends Function {
	new (title: string, options?: NotificationOptions): Notification;
	readonly prototype: Notification;
	readonly permission?: NotificationPermission;
	requestPermission?(deprecatedCallback?: Function): Promise<NotificationPermission> | void;
	readonly maxActions?: number;
}

export interface NotificationEvent extends ExtendableEvent {
	readonly notification?: EventTarget;
	readonly action?: string;
}

export interface NotificationEventConstructor extends Function {
	new (type: string, eventInitDict: NotificationEventInit): NotificationEvent;
	readonly prototype: NotificationEvent;
}

export interface IdleDeadline {
	timeRemaining(): number;
	readonly didTimeout: boolean;
}

export interface IdleDeadlineConstructor extends Function {
	readonly prototype: IdleDeadline;
}

export interface WEBGL_lose_context {
	loseContext(): void;
	restoreContext(): void;
}

export interface WEBGL_lose_contextConstructor extends Function {
	readonly prototype: WEBGL_lose_context;
}

export interface CSSScopeRule extends CSSGroupingRule {
	readonly start: string | null;
	readonly end: string | null;
}

export interface CSSScopeRuleConstructor extends Function {
	readonly prototype: CSSScopeRule;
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

