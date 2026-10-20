// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Animation, ReadableStream, WritableStream } from "./part-003.ts";
import type { CSSGroupingRule, CSSRule } from "./part-008.ts";
import type { PerformanceEntry } from "./part-013.ts";
import type { WebGLQuery } from "./part-015.ts";
import type { Blob } from "./part-016.ts";
import type { Credential, SVGAnimatedEnumeration, SVGAnimatedInteger, SVGAnimatedLength, SVGAnimatedNumber, SVGAnimatedString, SVGElement } from "./part-018.ts";
import type { WebGLTexture } from "./part-020.ts";
import type { Event, EventTarget, Node } from "./part-021.ts";
import type { TextTrackCue } from "./part-030.ts";
import type { Screen } from "./part-037.ts";
import type { URL } from "./part-038.ts";
import type { AudioSessionType } from "./part-040.ts";
import type { BinaryType, CloseEventInit } from "./part-041.ts";
import type { CookieInit, CookieListItem, CookieStoreDeleteOptions, CookieStoreGetOptions } from "./part-042.ts";
import type { FileSystemFlags } from "./part-043.ts";
import type { IdleOptions } from "./part-046.ts";
import type { MediaCapabilitiesDecodingInfo, MediaCapabilitiesEncodingInfo, MediaDecodingConfiguration, MediaEncodingConfiguration } from "./part-047.ts";
import type { PermissionState } from "./part-049.ts";
import type { ScreenIdleState, SerialInputSignals, SerialOptions, SerialOutputSignals, SerialPortInfo, SerialPortRequestOptions } from "./part-052.ts";
import type { TransitionEventInit, UserIdleState } from "./part-054.ts";

export interface SVGFETurbulenceElement extends SVGElement {
	readonly baseFrequencyX: SVGAnimatedNumber;
	readonly baseFrequencyY: SVGAnimatedNumber;
	readonly numOctaves: SVGAnimatedInteger;
	readonly seed: SVGAnimatedNumber;
	readonly stitchTiles: SVGAnimatedEnumeration;
	readonly type: SVGAnimatedEnumeration;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly result: SVGAnimatedString;
}

export interface SVGFETurbulenceElementConstructor extends Function {
	readonly prototype: SVGFETurbulenceElement;
}

export interface PerformanceServerTiming {
	readonly name: string;
	readonly duration: number;
	readonly description: string;
	toJSON(): unknown;
}

export interface PerformanceServerTimingConstructor extends Function {
	readonly prototype: PerformanceServerTiming;
}

export interface AudioSession extends EventTarget {
	type: AudioSessionType;
}

export interface AudioSessionConstructor extends Function {
	readonly prototype: AudioSession;
}

export interface EXT_disjoint_timer_query_webgl2 {
	queryCounterEXT(query: WebGLQuery, target: number): void;
}

export interface EXT_disjoint_timer_query_webgl2Constructor extends Function {
	readonly prototype: EXT_disjoint_timer_query_webgl2;
}

export interface MediaCapabilities {
	decodingInfo(configuration: MediaDecodingConfiguration): Promise<MediaCapabilitiesDecodingInfo>;
	encodingInfo(configuration: MediaEncodingConfiguration): Promise<MediaCapabilitiesEncodingInfo>;
}

export interface MediaCapabilitiesConstructor extends Function {
	readonly prototype: MediaCapabilities;
}

export interface TransitionEvent extends Event {
	readonly propertyName: string;
	readonly elapsedTime: number;
	readonly pseudoElement: string;
	readonly animation?: CSSTransition | null;
}

export interface TransitionEventConstructor extends Function {
	new (type: string, transitionEventInitDict?: TransitionEventInit): TransitionEvent;
	readonly prototype: TransitionEvent;
}

export interface Serial extends EventTarget {
	getPorts(): Promise<Iterable<SerialPort>>;
	requestPort(options?: SerialPortRequestOptions): Promise<SerialPort>;
}

export interface SerialConstructor extends Function {
	readonly prototype: Serial;
}

export interface SerialPort extends EventTarget {
	onconnect: unknown;
	ondisconnect: unknown;
	readonly connected?: boolean;
	readonly readable: ReadableStream | null;
	readonly writable: WritableStream | null;
	getInfo(): SerialPortInfo;
	open(options: SerialOptions): Promise<void>;
	setSignals(signals?: SerialOutputSignals): Promise<void>;
	getSignals(): Promise<SerialInputSignals>;
	close(): Promise<void>;
	forget?(): Promise<void>;
}

export interface SerialPortConstructor extends Function {
	readonly prototype: SerialPort;
}

export interface Permissions {
	query(permissionDesc: unknown): Promise<PermissionStatus>;
}

export interface PermissionsConstructor extends Function {
	readonly prototype: Permissions;
}

export interface PermissionStatus extends EventTarget {
	readonly state: PermissionState;
	readonly name: string;
	onchange?: unknown;
}

export interface PermissionStatusConstructor extends Function {
	readonly prototype: PermissionStatus;
}

export interface WebSocket extends EventTarget {
	readonly url: string;
	readonly readyState: number;
	readonly bufferedAmount: number;
	onopen: unknown;
	onerror: unknown;
	onclose: unknown;
	readonly extensions: string;
	readonly protocol: string;
	close(code?: number, reason?: string | URL): void;
	onmessage: unknown;
	binaryType: BinaryType;
	send(data: ArrayBuffer | ArrayBufferView | Blob | string | URL): void;
}

export interface WebSocketConstructor extends Function {
	new (url: string | URL, protocols?: string | Iterable<string>): WebSocket;
	readonly prototype: WebSocket;
}

export interface CloseEvent extends Event {
	readonly wasClean: boolean;
	readonly code: number;
	readonly reason: string;
}

export interface CloseEventConstructor extends Function {
	new (type: string, eventInitDict?: CloseEventInit): CloseEvent;
	readonly prototype: CloseEvent;
}

export interface CSSCounterStyleRule extends CSSRule {
	name: string;
	system: string;
	symbols: string;
	additiveSymbols: string;
	negative: string;
	prefix: string;
	suffix: string;
	range: string;
	pad: string;
	speakAs: string;
	fallback: string;
}

export interface CSSCounterStyleRuleConstructor extends Function {
	readonly prototype: CSSCounterStyleRule;
}

export interface OVR_multiview2 {
	framebufferTextureMultiviewOVR(target: number, attachment: number, texture: WebGLTexture | null, level: number, baseViewIndex: number, numViews: number): void;
}

export interface OVR_multiview2Constructor extends Function {
	readonly prototype: OVR_multiview2;
}

export interface ScreenDetails extends EventTarget {
	readonly screens: Iterable<ScreenDetailed>;
	readonly currentScreen: ScreenDetailed;
	onscreenschange: unknown;
	oncurrentscreenchange: unknown;
}

export interface ScreenDetailsConstructor extends Function {
	readonly prototype: ScreenDetails;
}

export interface ScreenDetailed extends Screen {
	readonly availLeft: number;
	readonly availTop: number;
	readonly left: number;
	readonly top: number;
	readonly isPrimary: boolean;
	readonly isInternal: boolean;
	readonly devicePixelRatio: number;
	readonly label: string;
}

export interface ScreenDetailedConstructor extends Function {
	readonly prototype: ScreenDetailed;
}

export interface DataCue extends TextTrackCue {
	value: unknown;
	readonly type: string;
}

export interface DataCueConstructor extends Function {
	new (startTime: number, endTime: number, value: unknown, type?: string): DataCue;
	readonly prototype: DataCue;
}

export interface DigitalCredential extends Credential {
	toJSON(): unknown;
	readonly protocol: unknown;
	readonly data: unknown;
}

export interface DigitalCredentialConstructor extends Function {
	readonly prototype: DigitalCredential;
	userAgentAllowsProtocol(protocol: string): boolean;
}

export interface PerformanceEventTiming extends PerformanceEntry {
	readonly processingStart: number;
	readonly processingEnd: number;
	readonly cancelable: boolean;
	readonly target?: Node | null;
	readonly interactionId?: number;
	toJSON(): unknown;
}

export interface PerformanceEventTimingConstructor extends Function {
	readonly prototype: PerformanceEventTiming;
}

export interface EventCounts {
	readonly size: number;
	get(key: string): number | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, number]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<number>;
}

export interface EventCountsConstructor extends Function {
	readonly prototype: EventCounts;
}

export interface IdleDetector extends EventTarget {
	readonly userState: UserIdleState | null;
	readonly screenState: ScreenIdleState | null;
	onchange: unknown;
	start(options?: IdleOptions): Promise<void>;
}

export interface IdleDetectorConstructor extends Function {
	new (): IdleDetector;
	readonly prototype: IdleDetector;
	requestPermission(): Promise<PermissionState>;
}

export interface FileSystemEntry {
	readonly isFile: boolean;
	readonly isDirectory: boolean;
	readonly name: string;
	readonly fullPath: string;
	readonly filesystem: FileSystem;
	getParent(successCallback?: Function, errorCallback?: Function): void;
}

export interface FileSystemEntryConstructor extends Function {
	readonly prototype: FileSystemEntry;
}

export interface FileSystemDirectoryEntry extends FileSystemEntry {
	createReader(): FileSystemDirectoryReader;
	getFile(path?: string | URL | null, options?: FileSystemFlags, successCallback?: Function, errorCallback?: Function): void;
	getDirectory(path?: string | URL | null, options?: FileSystemFlags, successCallback?: Function, errorCallback?: Function): void;
}

export interface FileSystemDirectoryEntryConstructor extends Function {
	readonly prototype: FileSystemDirectoryEntry;
}

export interface FileSystemDirectoryReader {
	readEntries(successCallback: Function, errorCallback?: Function): void;
}

export interface FileSystemDirectoryReaderConstructor extends Function {
	readonly prototype: FileSystemDirectoryReader;
}

export interface FileSystemFileEntry extends FileSystemEntry {
	file(successCallback: Function, errorCallback?: Function): void;
}

export interface FileSystemFileEntryConstructor extends Function {
	readonly prototype: FileSystemFileEntry;
}

export interface FileSystem {
	readonly name: string;
	readonly root: FileSystemDirectoryEntry;
}

export interface FileSystemConstructor extends Function {
	readonly prototype: FileSystem;
}

export interface OES_standard_derivatives {

}

export interface OES_standard_derivativesConstructor extends Function {
	readonly prototype: OES_standard_derivatives;
}

export interface CSSStartingStyleRule extends CSSGroupingRule {

}

export interface CSSStartingStyleRuleConstructor extends Function {
	readonly prototype: CSSStartingStyleRule;
}

export interface CSSTransition extends Animation {
	readonly transitionProperty: string;
}

export interface CSSTransitionConstructor extends Function {
	readonly prototype: CSSTransition;
}

export interface XRCamera {
	readonly width: number;
	readonly height: number;
}

export interface XRCameraConstructor extends Function {
	readonly prototype: XRCamera;
}

export interface CookieStore extends EventTarget {
	get(name: string | URL): Promise<CookieListItem | null>;
	get(options?: CookieStoreGetOptions): Promise<CookieListItem | null>;
	getAll(name: string | URL): Promise<Iterable<CookieListItem>>;
	getAll(options?: CookieStoreGetOptions): Promise<Iterable<CookieListItem>>;
	set(name: string | URL, value: string | URL): Promise<void>;
	set(options: CookieInit): Promise<void>;
	delete(name: string | URL): Promise<void>;
	delete(options: CookieStoreDeleteOptions): Promise<void>;
	onchange: unknown;
}

export interface CookieStoreConstructor extends Function {
	readonly prototype: CookieStore;
}

export interface CookieStoreManager {
	subscribe(subscriptions: Iterable<CookieStoreGetOptions>): Promise<void>;
	getSubscriptions(): Promise<Iterable<CookieStoreGetOptions>>;
	unsubscribe(subscriptions: Iterable<CookieStoreGetOptions>): Promise<void>;
}

export interface CookieStoreManagerConstructor extends Function {
	readonly prototype: CookieStoreManager;
}

