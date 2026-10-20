// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { ReadableStream } from "./part-003.ts";
import type { CSSMathSum, CSSUnitValue } from "./part-014.ts";
import type { Credential } from "./part-018.ts";
import type { EventTarget } from "./part-021.ts";
import type { ExtendableEvent } from "./part-025.ts";
import type { Request, Response } from "./part-027.ts";
import type { URL } from "./part-038.ts";
import type { Availability, BackgroundFetchEventInit, BackgroundFetchFailureReason, BackgroundFetchOptions, BackgroundFetchResult, BackgroundFetchUIOptions } from "./part-040.ts";
import type { CSSNumericType, CacheQueryOptions } from "./part-041.ts";
import type { OrientationLockType, OrientationType, PerformanceObserverInit } from "./part-049.ts";
import type { Report, ReportingObserverOptions, RequestDeviceOptions } from "./part-052.ts";
import type { SummarizerCreateCoreOptions, SummarizerCreateOptions, SummarizerFormat, SummarizerLength, SummarizerSummarizeOptions, SummarizerType } from "./part-053.ts";

export interface BackgroundFetchManager {
	fetch(id: string, requests: Request | string | URL | Iterable<Request | string | URL>, options?: BackgroundFetchOptions): Promise<BackgroundFetchRegistration>;
	get(id: string): Promise<BackgroundFetchRegistration | null>;
	getIds(): Promise<Iterable<string>>;
}

export interface BackgroundFetchManagerConstructor extends Function {
	readonly prototype: BackgroundFetchManager;
}

export interface BackgroundFetchRegistration extends EventTarget {
	readonly id: string;
	readonly uploadTotal: number;
	readonly uploaded: number;
	readonly downloadTotal: number;
	readonly downloaded: number;
	readonly result: BackgroundFetchResult;
	readonly failureReason: BackgroundFetchFailureReason;
	readonly recordsAvailable: boolean;
	onprogress: unknown;
	abort(): Promise<boolean>;
	match(request: Request | string | URL, options?: CacheQueryOptions): Promise<BackgroundFetchRecord>;
	matchAll(request?: Request | string | URL, options?: CacheQueryOptions): Promise<Iterable<BackgroundFetchRecord>>;
}

export interface BackgroundFetchRegistrationConstructor extends Function {
	readonly prototype: BackgroundFetchRegistration;
}

export interface BackgroundFetchRecord {
	readonly request: Request;
	readonly responseReady: Promise<Response>;
}

export interface BackgroundFetchRecordConstructor extends Function {
	readonly prototype: BackgroundFetchRecord;
}

export interface BackgroundFetchEvent extends ExtendableEvent {
	readonly registration: BackgroundFetchRegistration;
}

export interface BackgroundFetchEventConstructor extends Function {
	new (type: string, init: BackgroundFetchEventInit): BackgroundFetchEvent;
	readonly prototype: BackgroundFetchEvent;
}

export interface BackgroundFetchUpdateUIEvent extends BackgroundFetchEvent {
	updateUI(options?: BackgroundFetchUIOptions): Promise<void>;
}

export interface BackgroundFetchUpdateUIEventConstructor extends Function {
	new (type: string, init: BackgroundFetchEventInit): BackgroundFetchUpdateUIEvent;
	readonly prototype: BackgroundFetchUpdateUIEvent;
}

export interface WEBGL_debug_renderer_info {

}

export interface WEBGL_debug_renderer_infoConstructor extends Function {
	readonly prototype: WEBGL_debug_renderer_info;
}

export interface OTPCredential extends Credential {
	readonly code: string;
}

export interface OTPCredentialConstructor extends Function {
	readonly prototype: OTPCredential;
}

export interface Bluetooth extends EventTarget {
	getAvailability?(): Promise<boolean>;
	requestDevice(options?: RequestDeviceOptions): Promise<BluetoothDevice>;
}

export interface BluetoothConstructor extends Function {
	readonly prototype: Bluetooth;
}

export interface BluetoothDevice extends EventTarget {
	readonly id: string;
	readonly name: string | null;
	readonly gatt: BluetoothRemoteGATTServer | null;
	ongattserverdisconnected: unknown;
}

export interface BluetoothDeviceConstructor extends Function {
	readonly prototype: BluetoothDevice;
}

export interface BluetoothRemoteGATTServer {
	readonly device: BluetoothDevice;
	readonly connected: boolean;
	connect(): Promise<BluetoothRemoteGATTServer>;
	disconnect(): void;
	getPrimaryService(service: string | number): Promise<BluetoothRemoteGATTService>;
	getPrimaryServices(service?: string | number): Promise<Iterable<BluetoothRemoteGATTService>>;
}

export interface BluetoothRemoteGATTServerConstructor extends Function {
	readonly prototype: BluetoothRemoteGATTServer;
}

export interface BluetoothRemoteGATTService extends EventTarget {
	readonly device: BluetoothDevice;
	readonly uuid: string;
	readonly isPrimary: boolean;
	getCharacteristic(characteristic: string | number): Promise<BluetoothRemoteGATTCharacteristic>;
	getCharacteristics(characteristic?: string | number): Promise<Iterable<BluetoothRemoteGATTCharacteristic>>;
}

export interface BluetoothRemoteGATTServiceConstructor extends Function {
	readonly prototype: BluetoothRemoteGATTService;
}

export interface BluetoothRemoteGATTCharacteristic extends EventTarget {
	readonly service: BluetoothRemoteGATTService;
	readonly uuid: string;
	readonly properties: BluetoothCharacteristicProperties;
	readonly value: DataView | null;
	getDescriptor?(descriptor: string | number): Promise<BluetoothRemoteGATTDescriptor>;
	getDescriptors?(descriptor?: string | number): Promise<Iterable<BluetoothRemoteGATTDescriptor>>;
	readValue(): Promise<DataView>;
	writeValue(value: ArrayBuffer | ArrayBufferView): Promise<void>;
	writeValueWithResponse?(value: ArrayBuffer | ArrayBufferView): Promise<void>;
	writeValueWithoutResponse?(value: ArrayBuffer | ArrayBufferView): Promise<void>;
	startNotifications(): Promise<BluetoothRemoteGATTCharacteristic>;
	stopNotifications(): Promise<BluetoothRemoteGATTCharacteristic>;
	oncharacteristicvaluechanged: unknown;
}

export interface BluetoothRemoteGATTCharacteristicConstructor extends Function {
	readonly prototype: BluetoothRemoteGATTCharacteristic;
}

export interface BluetoothCharacteristicProperties {
	readonly broadcast: boolean;
	readonly read: boolean;
	readonly writeWithoutResponse: boolean;
	readonly write: boolean;
	readonly notify: boolean;
	readonly indicate: boolean;
	readonly authenticatedSignedWrites: boolean;
	readonly reliableWrite: boolean;
	readonly writableAuxiliaries: boolean;
}

export interface BluetoothCharacteristicPropertiesConstructor extends Function {
	readonly prototype: BluetoothCharacteristicProperties;
}

export interface BluetoothRemoteGATTDescriptor {
	readonly characteristic: BluetoothRemoteGATTCharacteristic;
	readonly uuid: string;
	readonly value: DataView | null;
	readValue(): Promise<DataView>;
	writeValue(value: ArrayBuffer | ArrayBufferView): Promise<void>;
}

export interface BluetoothRemoteGATTDescriptorConstructor extends Function {
	readonly prototype: BluetoothRemoteGATTDescriptor;
}

export interface BluetoothUUID {

}

export interface BluetoothUUIDConstructor extends Function {
	readonly prototype: BluetoothUUID;
	getService(name: string | number): string;
	getCharacteristic(name: string | number): string;
	getDescriptor(name: string | number): string;
	canonicalUUID(alias: number): string;
}

export interface ScreenOrientation extends EventTarget {
	lock?(orientation: OrientationLockType): Promise<void>;
	unlock?(): void;
	readonly type: OrientationType;
	readonly angle: number;
	onchange: unknown;
}

export interface ScreenOrientationConstructor extends Function {
	readonly prototype: ScreenOrientation;
}

export interface ReportingObserver {
	observe(): void;
	disconnect(): void;
	takeRecords(): Iterable<Report>;
}

export interface ReportingObserverConstructor extends Function {
	new (callback: Function, options?: ReportingObserverOptions): ReportingObserver;
	readonly prototype: ReportingObserver;
}

export interface Summarizer {
	summarize(input: string, options?: SummarizerSummarizeOptions): Promise<string>;
	summarizeStreaming(input: string, options?: SummarizerSummarizeOptions): ReadableStream;
	readonly sharedContext: string;
	readonly type: SummarizerType;
	readonly format: SummarizerFormat;
	readonly length: SummarizerLength;
	readonly expectedInputLanguages: Iterable<string> | null;
	readonly expectedContextLanguages: Iterable<string> | null;
	readonly outputLanguage: string | null;
	measureInputUsage(input: string, options?: SummarizerSummarizeOptions): Promise<number>;
	readonly inputQuota: number;
	destroy(): void;
}

export interface SummarizerConstructor extends Function {
	readonly prototype: Summarizer;
	create(options?: SummarizerCreateOptions): Promise<Summarizer>;
	availability(options?: SummarizerCreateCoreOptions): Promise<Availability>;
}

export interface CreateMonitor extends EventTarget {
	ondownloadprogress: unknown;
}

export interface CreateMonitorConstructor extends Function {
	readonly prototype: CreateMonitor;
}

export interface OES_fbo_render_mipmap {

}

export interface OES_fbo_render_mipmapConstructor extends Function {
	readonly prototype: OES_fbo_render_mipmap;
}

export interface KHR_parallel_shader_compile {

}

export interface KHR_parallel_shader_compileConstructor extends Function {
	readonly prototype: KHR_parallel_shader_compile;
}

export interface PerformanceEntry {
	readonly name: string;
	readonly entryType: string;
	readonly startTime: number;
	readonly duration: number;
	readonly navigationId?: number;
	toJSON(): unknown;
}

export interface PerformanceEntryConstructor extends Function {
	readonly prototype: PerformanceEntry;
}

export interface PerformanceObserver {
	observe(options?: PerformanceObserverInit): void;
	disconnect(): void;
	takeRecords(): Iterable<PerformanceEntry>;
}

export interface PerformanceObserverConstructor extends Function {
	new (callback: Function): PerformanceObserver;
	readonly prototype: PerformanceObserver;
	readonly supportedEntryTypes: Iterable<string>;
}

export interface PerformanceObserverEntryList {
	getEntries(): Iterable<PerformanceEntry>;
	getEntriesByType(type: string): Iterable<PerformanceEntry>;
	getEntriesByName(name: string, type?: string): Iterable<PerformanceEntry>;
}

export interface PerformanceObserverEntryListConstructor extends Function {
	readonly prototype: PerformanceObserverEntryList;
}

export interface CSSStyleValue {

}

export interface CSSStyleValueConstructor extends Function {
	readonly prototype: CSSStyleValue;
	parse(property: string | URL, cssText: string | URL): CSSStyleValue;
	parseAll(property: string | URL, cssText: string | URL): Iterable<CSSStyleValue>;
}

export interface StylePropertyMapReadOnly {
	entries(): IterableIterator<[string, Iterable<CSSStyleValue>]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<Iterable<CSSStyleValue>>;
	get(property: string | URL): CSSStyleValue | undefined;
	getAll(property: string | URL): Iterable<CSSStyleValue>;
	has(property: string | URL): boolean;
	readonly size: number;
}

export interface StylePropertyMapReadOnlyConstructor extends Function {
	readonly prototype: StylePropertyMapReadOnly;
}

export interface StylePropertyMap extends StylePropertyMapReadOnly {
	set(property: string | URL, ...values: (CSSStyleValue | string | URL)[]): void;
	append(property: string | URL, ...values: (CSSStyleValue | string | URL)[]): void;
	delete(property: string | URL): void;
	clear(): void;
}

export interface StylePropertyMapConstructor extends Function {
	readonly prototype: StylePropertyMap;
}

export interface CSSUnparsedValue extends CSSStyleValue {
	values(): IterableIterator<string | CSSVariableReferenceValue>;
	readonly length: number;
}

export interface CSSUnparsedValueConstructor extends Function {
	new (members: Iterable<string | URL | CSSVariableReferenceValue>): CSSUnparsedValue;
	readonly prototype: CSSUnparsedValue;
}

export interface CSSVariableReferenceValue {
	variable: string;
	readonly fallback: CSSUnparsedValue | null;
}

export interface CSSVariableReferenceValueConstructor extends Function {
	new (variable: string | URL, fallback?: CSSUnparsedValue | null): CSSVariableReferenceValue;
	readonly prototype: CSSVariableReferenceValue;
}

export interface CSSKeywordValue extends CSSStyleValue {
	value: string;
}

export interface CSSKeywordValueConstructor extends Function {
	new (value: string | URL): CSSKeywordValue;
	readonly prototype: CSSKeywordValue;
}

export interface CSSNumericValue extends CSSStyleValue {
	add(...values: (number | CSSNumericValue)[]): CSSNumericValue;
	sub(...values: (number | CSSNumericValue)[]): CSSNumericValue;
	mul(...values: (number | CSSNumericValue)[]): CSSNumericValue;
	div(...values: (number | CSSNumericValue)[]): CSSNumericValue;
	min(...values: (number | CSSNumericValue)[]): CSSNumericValue;
	max(...values: (number | CSSNumericValue)[]): CSSNumericValue;
	equals(...value: (number | CSSNumericValue)[]): boolean;
	to(unit: string | URL): CSSUnitValue;
	toSum(...units: (string | URL)[]): CSSMathSum;
	type(): CSSNumericType;
}

export interface CSSNumericValueConstructor extends Function {
	readonly prototype: CSSNumericValue;
	parse(cssText: string | URL): CSSNumericValue;
}

