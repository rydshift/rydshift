// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { ReadableStream, WritableStream } from "./part-003.ts";
import type { PerformanceEntry } from "./part-013.ts";
import type { XRRigidTransform } from "./part-017.ts";
import type { WebGLTexture } from "./part-020.ts";
import type { Event, EventTarget, Node } from "./part-021.ts";
import type { DocumentFragment } from "./part-022.ts";
import type { DOMRectReadOnly } from "./part-024.ts";
import type { ExtendableEvent } from "./part-025.ts";
import type { TextTrackCue } from "./part-030.ts";
import type { URL } from "./part-038.ts";
import type { AlignSetting } from "./part-039.ts";
import type { DevicePostureType, DirectionSetting } from "./part-042.ts";
import type { FontFaceDescriptors, FontFaceLoadStatus, FontFaceSetLoadEventInit, FontFaceSetLoadStatus } from "./part-043.ts";
import type { LineAlignSetting, MIDIConnectionEventInit, MIDIMessageEventInit, MIDIPortConnectionState, MIDIPortDeviceState, MIDIPortType } from "./part-047.ts";
import type { PositionAlignSetting } from "./part-050.ts";
import type { ScrollSetting } from "./part-052.ts";
import type { SyncEventInit } from "./part-053.ts";
import type { WebTransportCloseInfo, WebTransportCongestionControl, WebTransportConnectionStats, WebTransportOptions, WebTransportReceiveStreamStats, WebTransportReliabilityMode, WebTransportSendOptions, WebTransportSendStreamOptions, WebTransportSendStreamStats } from "./part-055.ts";

export interface FontFace {
	family: string;
	style: string;
	weight: string;
	stretch: string;
	unicodeRange: string;
	featureSettings?: string;
	variationSettings?: string;
	display: string;
	ascentOverride?: string;
	descentOverride?: string;
	lineGapOverride?: string;
	readonly status: FontFaceLoadStatus;
	load(): Promise<FontFace>;
	readonly loaded: Promise<FontFace>;
}

export interface FontFaceConstructor extends Function {
	new (family: string, source: string | ArrayBuffer | ArrayBufferView, descriptors?: FontFaceDescriptors): FontFace;
	readonly prototype: FontFace;
}

export interface FontFaceSetLoadEvent extends Event {
	readonly fontfaces: Iterable<FontFace>;
}

export interface FontFaceSetLoadEventConstructor extends Function {
	new (type: string, eventInitDict?: FontFaceSetLoadEventInit): FontFaceSetLoadEvent;
	readonly prototype: FontFaceSetLoadEvent;
}

export interface FontFaceSet extends EventTarget {
	readonly size: number;
	has(value: FontFace): boolean;
	values?(): IterableIterator<FontFace>;
	add(value: FontFace): FontFaceSet;
	add(font: FontFace): FontFaceSet;
	delete(value: FontFace): boolean;
	delete(font: FontFace): boolean;
	clear(): void;
	clear(): void;
	onloading?: unknown;
	onloadingdone?: unknown;
	onloadingerror?: unknown;
	load(font: string, text?: string): Promise<Iterable<FontFace>>;
	check(font: string, text?: string): boolean;
	readonly ready: Promise<FontFaceSet>;
	readonly status: FontFaceSetLoadStatus;
}

export interface FontFaceSetConstructor extends Function {
	readonly prototype: FontFaceSet;
}

export interface LayoutShift extends PerformanceEntry {
	readonly value: number;
	readonly hadRecentInput: boolean;
	readonly lastInputTime: number;
	readonly sources?: Iterable<LayoutShiftAttribution>;
	toJSON(): unknown;
}

export interface LayoutShiftConstructor extends Function {
	readonly prototype: LayoutShift;
}

export interface LayoutShiftAttribution {
	readonly node: Node | null;
	readonly previousRect: DOMRectReadOnly;
	readonly currentRect: DOMRectReadOnly;
}

export interface LayoutShiftAttributionConstructor extends Function {
	readonly prototype: LayoutShiftAttribution;
}

export interface VTTCue extends TextTrackCue {
	region?: VTTRegion | null;
	vertical: DirectionSetting;
	snapToLines: boolean;
	line: unknown;
	lineAlign?: LineAlignSetting;
	position: unknown;
	positionAlign?: PositionAlignSetting;
	size: number;
	align: AlignSetting;
	text: string;
	getCueAsHTML(): DocumentFragment;
}

export interface VTTCueConstructor extends Function {
	new (startTime: number, endTime: number, text: string): VTTCue;
	readonly prototype: VTTCue;
}

export interface VTTRegion {
	id: string;
	width: number;
	lines?: number;
	regionAnchorX: number;
	regionAnchorY: number;
	viewportAnchorX: number;
	viewportAnchorY: number;
	scroll: ScrollSetting;
}

export interface VTTRegionConstructor extends Function {
	new (): VTTRegion;
	readonly prototype: VTTRegion;
}

export interface XRDepthInformation {
	readonly width: number;
	readonly height: number;
	readonly normDepthBufferFromNormView: XRRigidTransform;
	readonly rawValueToMeters: number;
	readonly projectionMatrix?: unknown;
	readonly transform?: XRRigidTransform;
}

export interface XRDepthInformationConstructor extends Function {
	readonly prototype: XRDepthInformation;
}

export interface XRCPUDepthInformation extends XRDepthInformation {
	readonly data: ArrayBuffer;
	getDepthInMeters(x: number, y: number): number;
}

export interface XRCPUDepthInformationConstructor extends Function {
	readonly prototype: XRCPUDepthInformation;
}

export interface XRWebGLDepthInformation extends XRDepthInformation {
	readonly texture: WebGLTexture;
}

export interface XRWebGLDepthInformationConstructor extends Function {
	readonly prototype: XRWebGLDepthInformation;
}

export interface SyncManager {
	register(tag: string): Promise<void>;
	getTags(): Promise<Iterable<string>>;
}

export interface SyncManagerConstructor extends Function {
	readonly prototype: SyncManager;
}

export interface SyncEvent extends ExtendableEvent {
	readonly tag: string;
	readonly lastChance: boolean;
}

export interface SyncEventConstructor extends Function {
	new (type: string, init: SyncEventInit): SyncEvent;
	readonly prototype: SyncEvent;
}

export interface DevicePosture extends EventTarget {
	readonly type: DevicePostureType;
	onchange: unknown;
}

export interface DevicePostureConstructor extends Function {
	readonly prototype: DevicePosture;
}

export interface MIDIInputMap {
	readonly size: number;
	get(key: string): MIDIInput | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, MIDIInput]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<MIDIInput>;
}

export interface MIDIInputMapConstructor extends Function {
	readonly prototype: MIDIInputMap;
}

export interface MIDIOutputMap {
	readonly size: number;
	get(key: string): MIDIOutput | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, MIDIOutput]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<MIDIOutput>;
}

export interface MIDIOutputMapConstructor extends Function {
	readonly prototype: MIDIOutputMap;
}

export interface MIDIAccess extends EventTarget {
	readonly inputs: MIDIInputMap;
	readonly outputs: MIDIOutputMap;
	onstatechange?: unknown;
	readonly sysexEnabled: boolean;
}

export interface MIDIAccessConstructor extends Function {
	readonly prototype: MIDIAccess;
}

export interface MIDIPort extends EventTarget {
	readonly id: string;
	readonly manufacturer: string | null;
	readonly name: string | null;
	readonly type: MIDIPortType;
	readonly version: string | null;
	readonly state: MIDIPortDeviceState;
	readonly connection: MIDIPortConnectionState;
	onstatechange: unknown;
	open(): Promise<MIDIPort>;
	close(): Promise<MIDIPort>;
}

export interface MIDIPortConstructor extends Function {
	readonly prototype: MIDIPort;
}

export interface MIDIInput extends MIDIPort {
	onmidimessage: unknown;
}

export interface MIDIInputConstructor extends Function {
	readonly prototype: MIDIInput;
}

export interface MIDIOutput extends MIDIPort {
	send(data: Iterable<number>, timestamp?: number): void;
	clear?(): void;
}

export interface MIDIOutputConstructor extends Function {
	readonly prototype: MIDIOutput;
}

export interface MIDIMessageEvent extends Event {
	readonly data: Uint8Array | null;
}

export interface MIDIMessageEventConstructor extends Function {
	new (type: string, eventInitDict?: MIDIMessageEventInit): MIDIMessageEvent;
	readonly prototype: MIDIMessageEvent;
}

export interface MIDIConnectionEvent extends Event {
	readonly port: MIDIPort | null;
}

export interface MIDIConnectionEventConstructor extends Function {
	new (type: string, eventInitDict?: MIDIConnectionEventInit): MIDIConnectionEvent;
	readonly prototype: MIDIConnectionEvent;
}

export interface CrashReportContext {
	initialize(length: number): Promise<void>;
	set(key: string, value: string): void;
	delete(key: string): void;
}

export interface CrashReportContextConstructor extends Function {
	readonly prototype: CrashReportContext;
}

export interface ANGLE_instanced_arrays {
	drawArraysInstancedANGLE(mode: number, first: number, count: number, primcount: number): void;
	drawElementsInstancedANGLE(mode: number, count: number, type: number, offset: number, primcount: number): void;
	vertexAttribDivisorANGLE(index: number, divisor: number): void;
}

export interface ANGLE_instanced_arraysConstructor extends Function {
	readonly prototype: ANGLE_instanced_arrays;
}

export interface WebTransportDatagramsWritable extends WritableStream {
	sendGroup: WebTransportSendGroup | null;
	sendOrder: number;
}

export interface WebTransportDatagramsWritableConstructor extends Function {
	readonly prototype: WebTransportDatagramsWritable;
}

export interface WebTransportDatagramDuplexStream {
	createWritable?(options?: WebTransportSendOptions): WebTransportDatagramsWritable;
	readonly readable: ReadableStream;
	readonly maxDatagramSize: number;
	incomingMaxAge: number | null;
	outgoingMaxAge: number | null;
	incomingMaxBufferedDatagrams?: number;
	outgoingMaxBufferedDatagrams?: number;
}

export interface WebTransportDatagramDuplexStreamConstructor extends Function {
	readonly prototype: WebTransportDatagramDuplexStream;
}

export interface WebTransport {
	getStats?(): Promise<WebTransportConnectionStats>;
	exportKeyingMaterial?(label: ArrayBuffer | ArrayBufferView, context: ArrayBuffer | ArrayBufferView, outputLength: number): Promise<Uint8Array>;
	readonly ready: Promise<void>;
	readonly reliability?: WebTransportReliabilityMode;
	readonly congestionControl?: WebTransportCongestionControl;
	anticipatedConcurrentIncomingUnidirectionalStreams?: number | null;
	anticipatedConcurrentIncomingBidirectionalStreams?: number | null;
	readonly protocol?: string;
	readonly closed: Promise<WebTransportCloseInfo>;
	readonly draining?: Promise<void>;
	close(closeInfo?: WebTransportCloseInfo): void;
	readonly datagrams: WebTransportDatagramDuplexStream;
	createBidirectionalStream(options?: WebTransportSendStreamOptions): Promise<WebTransportBidirectionalStream>;
	readonly incomingBidirectionalStreams: ReadableStream;
	createUnidirectionalStream?(options?: WebTransportSendStreamOptions): Promise<WritableStream>;
	readonly incomingUnidirectionalStreams: ReadableStream;
	createSendGroup?(): WebTransportSendGroup;
}

export interface WebTransportConstructor extends Function {
	new (url: string | URL, options?: WebTransportOptions): WebTransport;
	readonly prototype: WebTransport;
	readonly supportsReliableOnly?: boolean;
}

export interface WebTransportSendStream extends WritableStream {
	sendGroup?: WebTransportSendGroup | null;
	sendOrder?: number;
	getStats(): Promise<WebTransportSendStreamStats>;
}

export interface WebTransportSendStreamConstructor extends Function {
	readonly prototype: WebTransportSendStream;
}

export interface WebTransportSendGroup {
	getStats(): Promise<WebTransportSendStreamStats>;
}

export interface WebTransportSendGroupConstructor extends Function {
	readonly prototype: WebTransportSendGroup;
}

export interface WebTransportReceiveStream extends ReadableStream {
	getStats(): Promise<WebTransportReceiveStreamStats>;
}

export interface WebTransportReceiveStreamConstructor extends Function {
	readonly prototype: WebTransportReceiveStream;
}

export interface WebTransportBidirectionalStream {
	readonly readable: ReadableStream;
	readonly writable: WritableStream;
}

export interface WebTransportBidirectionalStreamConstructor extends Function {
	readonly prototype: WebTransportBidirectionalStream;
}

