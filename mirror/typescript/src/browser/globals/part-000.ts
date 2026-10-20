// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { DOMException } from "./part-005.ts";
import type { CSSNumericValue } from "./part-013.ts";
import type { Blob } from "./part-016.ts";
import type { SVGAnimatedEnumeration, SVGAnimatedLength, SVGElement } from "./part-018.ts";
import type { SVGAnimatedTransformList } from "./part-019.ts";
import type { Event, EventTarget } from "./part-021.ts";
import type { DOMStringList } from "./part-028.ts";
import type { ImageBitmap } from "./part-034.ts";
import type { URL } from "./part-038.ts";
import type { MediaStreamTrack, Sensor } from "./part-039.ts";
import type { AnimationPlaybackEventInit } from "./part-040.ts";
import type { BinaryType } from "./part-041.ts";
import type { GyroscopeSensorOptions, IDBCursorDirection, IDBDatabaseInfo, IDBGetAllOptions, IDBIndexParameters, IDBObjectStoreParameters, IDBRequestReadyState, IDBTransactionDurability, IDBTransactionMode, IDBTransactionOptions, IDBVersionChangeEventInit } from "./part-045.ts";
import type { IsInputPendingOptions } from "./part-046.ts";
import type { PhotoCapabilities, PhotoSettings, PresentationConnectionAvailableEventInit, PresentationConnectionCloseEventInit, PresentationConnectionCloseReason, PresentationConnectionState } from "./part-050.ts";

export interface AnimationPlaybackEvent extends Event {
	readonly currentTime: number | CSSNumericValue | null;
	readonly timelineTime: number | CSSNumericValue | null;
}

export interface AnimationPlaybackEventConstructor extends Function {
	new (type: string, eventInitDict?: AnimationPlaybackEventInit): AnimationPlaybackEvent;
	readonly prototype: AnimationPlaybackEvent;
}

export interface IDBRequest extends EventTarget {
	readonly result: unknown;
	readonly error: DOMException | null;
	readonly source: IDBObjectStore | IDBIndex | IDBCursor | null;
	readonly transaction: IDBTransaction | null;
	readonly readyState: IDBRequestReadyState;
	onsuccess: unknown;
	onerror: unknown;
}

export interface IDBRequestConstructor extends Function {
	readonly prototype: IDBRequest;
}

export interface IDBOpenDBRequest extends IDBRequest {
	onblocked: unknown;
	onupgradeneeded: unknown;
}

export interface IDBOpenDBRequestConstructor extends Function {
	readonly prototype: IDBOpenDBRequest;
}

export interface IDBVersionChangeEvent extends Event {
	readonly oldVersion: number;
	readonly newVersion: number | null;
}

export interface IDBVersionChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: IDBVersionChangeEventInit): IDBVersionChangeEvent;
	readonly prototype: IDBVersionChangeEvent;
}

export interface IDBFactory {
	open(name: string, version?: number): IDBOpenDBRequest;
	deleteDatabase(name: string): IDBOpenDBRequest;
	databases?(): Promise<Iterable<IDBDatabaseInfo>>;
	cmp(first: unknown, second: unknown): number;
}

export interface IDBFactoryConstructor extends Function {
	readonly prototype: IDBFactory;
}

export interface IDBDatabase extends EventTarget {
	readonly name: string;
	readonly version: number;
	readonly objectStoreNames: DOMStringList;
	transaction(storeNames: string | Iterable<string>, mode?: IDBTransactionMode, options?: IDBTransactionOptions): IDBTransaction;
	close(): void;
	createObjectStore(name: string, options?: IDBObjectStoreParameters): IDBObjectStore;
	deleteObjectStore(name: string): void;
	onabort: unknown;
	onclose: unknown;
	onversionchange: unknown;
}

export interface IDBDatabaseConstructor extends Function {
	readonly prototype: IDBDatabase;
}

export interface IDBObjectStore {
	name: string;
	readonly keyPath: unknown;
	readonly indexNames: DOMStringList;
	readonly transaction: IDBTransaction;
	readonly autoIncrement: boolean;
	put(value: unknown, key?: unknown): IDBRequest;
	add(value: unknown, key?: unknown): IDBRequest;
	delete(query: unknown): IDBRequest;
	clear(): IDBRequest;
	get(query: unknown): IDBRequest;
	getKey(query: unknown): IDBRequest;
	getAll(queryOrOptions?: unknown, count?: number): IDBRequest;
	getAllKeys(queryOrOptions?: unknown, count?: number): IDBRequest;
	getAllRecords?(options?: IDBGetAllOptions): IDBRequest;
	count(query?: unknown): IDBRequest;
	openCursor(query?: unknown, direction?: IDBCursorDirection): IDBRequest;
	openKeyCursor(query?: unknown, direction?: IDBCursorDirection): IDBRequest;
	index(name: string): IDBIndex;
	createIndex(name: string, keyPath: string | Iterable<string>, options?: IDBIndexParameters): IDBIndex;
	deleteIndex(name: string): void;
}

export interface IDBObjectStoreConstructor extends Function {
	readonly prototype: IDBObjectStore;
}

export interface IDBIndex {
	name: string;
	readonly objectStore: IDBObjectStore;
	readonly keyPath: unknown;
	readonly multiEntry: boolean;
	readonly unique: boolean;
	get(query: unknown): IDBRequest;
	getKey(query: unknown): IDBRequest;
	getAll(queryOrOptions?: unknown, count?: number): IDBRequest;
	getAllKeys(queryOrOptions?: unknown, count?: number): IDBRequest;
	getAllRecords?(options?: IDBGetAllOptions): IDBRequest;
	count(query?: unknown): IDBRequest;
	openCursor(query?: unknown, direction?: IDBCursorDirection): IDBRequest;
	openKeyCursor(query?: unknown, direction?: IDBCursorDirection): IDBRequest;
}

export interface IDBIndexConstructor extends Function {
	readonly prototype: IDBIndex;
}

export interface IDBKeyRange {
	readonly lower: unknown;
	readonly upper: unknown;
	readonly lowerOpen: boolean;
	readonly upperOpen: boolean;
	includes(key: unknown): boolean;
}

export interface IDBKeyRangeConstructor extends Function {
	readonly prototype: IDBKeyRange;
	only(value: unknown): IDBKeyRange;
	lowerBound(lower: unknown, open?: boolean): IDBKeyRange;
	upperBound(upper: unknown, open?: boolean): IDBKeyRange;
	bound(lower: unknown, upper: unknown, lowerOpen?: boolean, upperOpen?: boolean): IDBKeyRange;
}

export interface IDBRecord {
	readonly key: unknown;
	readonly primaryKey: unknown;
	readonly value: unknown;
}

export interface IDBRecordConstructor extends Function {
	readonly prototype: IDBRecord;
}

export interface IDBCursor {
	readonly source: IDBObjectStore | IDBIndex;
	readonly direction: IDBCursorDirection;
	readonly key: unknown;
	readonly primaryKey: unknown;
	readonly request: IDBRequest;
	advance(count: number): void;
	continue(key?: unknown): void;
	continuePrimaryKey(key: unknown, primaryKey: unknown): void;
	update(value: unknown): IDBRequest;
	delete(): IDBRequest;
}

export interface IDBCursorConstructor extends Function {
	readonly prototype: IDBCursor;
}

export interface IDBCursorWithValue extends IDBCursor {
	readonly value: unknown;
}

export interface IDBCursorWithValueConstructor extends Function {
	readonly prototype: IDBCursorWithValue;
}

export interface IDBTransaction extends EventTarget {
	readonly objectStoreNames: DOMStringList;
	readonly mode: IDBTransactionMode;
	readonly durability?: IDBTransactionDurability;
	readonly db: IDBDatabase;
	readonly error: DOMException | null;
	objectStore(name: string): IDBObjectStore;
	commit(): void;
	abort(): void;
	onabort: unknown;
	oncomplete: unknown;
	onerror: unknown;
}

export interface IDBTransactionConstructor extends Function {
	readonly prototype: IDBTransaction;
}

export interface Gyroscope extends Sensor {
	readonly x: number | null;
	readonly y: number | null;
	readonly z: number | null;
}

export interface GyroscopeConstructor extends Function {
	new (sensorOptions?: GyroscopeSensorOptions): Gyroscope;
	readonly prototype: Gyroscope;
}

export interface Scheduling {
	isInputPending(isInputPendingOptions?: IsInputPendingOptions): boolean;
}

export interface SchedulingConstructor extends Function {
	readonly prototype: Scheduling;
}

export interface FragmentDirective {

}

export interface FragmentDirectiveConstructor extends Function {
	readonly prototype: FragmentDirective;
}

export interface Presentation {
	defaultRequest: PresentationRequest | null;
	readonly receiver?: PresentationReceiver | null;
}

export interface PresentationConstructor extends Function {
	readonly prototype: Presentation;
}

export interface PresentationRequest extends EventTarget {
	start(): Promise<PresentationConnection>;
	reconnect(presentationId: string | URL): Promise<PresentationConnection>;
	getAvailability(): Promise<PresentationAvailability>;
	onconnectionavailable: unknown;
}

export interface PresentationRequestConstructor extends Function {
	new (url: string | URL): PresentationRequest;
	new (urls: Iterable<string | URL>): PresentationRequest;
	readonly prototype: PresentationRequest;
}

export interface PresentationAvailability extends EventTarget {
	readonly value: boolean;
	onchange: unknown;
}

export interface PresentationAvailabilityConstructor extends Function {
	readonly prototype: PresentationAvailability;
}

export interface PresentationConnectionAvailableEvent extends Event {
	readonly connection: PresentationConnection;
}

export interface PresentationConnectionAvailableEventConstructor extends Function {
	new (type: string, eventInitDict: PresentationConnectionAvailableEventInit): PresentationConnectionAvailableEvent;
	readonly prototype: PresentationConnectionAvailableEvent;
}

export interface PresentationConnection extends EventTarget {
	readonly id: string;
	readonly url?: string;
	readonly state: PresentationConnectionState;
	close?(): void;
	terminate?(): void;
	onconnect?: unknown;
	onclose?: unknown;
	onterminate?: unknown;
	binaryType: BinaryType;
	onmessage: unknown;
	send(message: string): void;
	send(data: Blob): void;
	send(data: unknown): void;
	send(data: ArrayBufferView): void;
}

export interface PresentationConnectionConstructor extends Function {
	readonly prototype: PresentationConnection;
}

export interface PresentationConnectionCloseEvent extends Event {
	readonly reason: PresentationConnectionCloseReason;
	readonly message: string;
}

export interface PresentationConnectionCloseEventConstructor extends Function {
	new (type: string, eventInitDict: PresentationConnectionCloseEventInit): PresentationConnectionCloseEvent;
	readonly prototype: PresentationConnectionCloseEvent;
}

export interface PresentationReceiver {
	readonly connectionList: Promise<PresentationConnectionList>;
}

export interface PresentationReceiverConstructor extends Function {
	readonly prototype: PresentationReceiver;
}

export interface PresentationConnectionList extends EventTarget {
	readonly connections: Iterable<PresentationConnection>;
	onconnectionavailable: unknown;
}

export interface PresentationConnectionListConstructor extends Function {
	readonly prototype: PresentationConnectionList;
}

export interface OES_draw_buffers_indexed {
	enableiOES(target: number, index: number): void;
	disableiOES(target: number, index: number): void;
	blendEquationiOES(buf: number, mode: number): void;
	blendEquationSeparateiOES(buf: number, modeRGB: number, modeAlpha: number): void;
	blendFunciOES(buf: number, src: number, dst: number): void;
	blendFuncSeparateiOES(buf: number, srcRGB: number, dstRGB: number, srcAlpha: number, dstAlpha: number): void;
	colorMaskiOES(buf: number, r: boolean, g: boolean, b: boolean, a: boolean): void;
}

export interface OES_draw_buffers_indexedConstructor extends Function {
	readonly prototype: OES_draw_buffers_indexed;
}

export interface ImageCapture {
	takePhoto?(photoSettings?: PhotoSettings): Promise<Blob>;
	getPhotoCapabilities(): Promise<PhotoCapabilities>;
	getPhotoSettings?(): Promise<PhotoSettings>;
	grabFrame?(): Promise<ImageBitmap>;
	readonly track: MediaStreamTrack;
}

export interface ImageCaptureConstructor extends Function {
	new (videoTrack: MediaStreamTrack): ImageCapture;
	readonly prototype: ImageCapture;
}

export interface WEBGL_compressed_texture_etc1 {

}

export interface WEBGL_compressed_texture_etc1Constructor extends Function {
	readonly prototype: WEBGL_compressed_texture_etc1;
}

export interface SVGClipPathElement extends SVGElement {
	readonly clipPathUnits: SVGAnimatedEnumeration;
	readonly transform: SVGAnimatedTransformList;
}

export interface SVGClipPathElementConstructor extends Function {
	readonly prototype: SVGClipPathElement;
}

export interface SVGMaskElement extends SVGElement {
	readonly maskUnits: SVGAnimatedEnumeration;
	readonly maskContentUnits: SVGAnimatedEnumeration;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
}

export interface SVGMaskElementConstructor extends Function {
	readonly prototype: SVGMaskElement;
}

