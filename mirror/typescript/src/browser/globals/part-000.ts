// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { IDBTransaction } from "./part-001.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { DOMStringList } from "./part-014.ts";
import type { ReadableStream } from "./part-028.ts";
import type { URL } from "./part-029.ts";
import type { WebGLQuery } from "./part-033.ts";
import type { DOMException } from "./part-035.ts";
import type { BlobPropertyBag } from "./part-041.ts";
import type { FilePropertyBag } from "./part-043.ts";
import type { IDBCursorDirection, IDBDatabaseInfo, IDBGetAllOptions, IDBIndexParameters, IDBObjectStoreParameters, IDBRequestReadyState, IDBTransactionMode, IDBTransactionOptions } from "./part-045.ts";
import type { IDBVersionChangeEventInit } from "./part-046.ts";
import type { SecurityPolicyViolationEventDisposition, SecurityPolicyViolationEventInit } from "./part-052.ts";

export interface ANGLE_instanced_arrays {
	drawArraysInstancedANGLE(mode: number, first: number, count: number, primcount: number): void;
	drawElementsInstancedANGLE(mode: number, count: number, type: number, offset: number, primcount: number): void;
	vertexAttribDivisorANGLE(index: number, divisor: number): void;
}

export interface ANGLE_instanced_arraysConstructor extends Function {
	readonly prototype: ANGLE_instanced_arrays;
}

export interface SecurityPolicyViolationEvent extends Event {
	readonly documentURI: string;
	readonly referrer: string;
	readonly blockedURI: string;
	readonly effectiveDirective: string;
	readonly violatedDirective: string;
	readonly originalPolicy: string;
	readonly sourceFile: string;
	readonly sample: string;
	readonly disposition: SecurityPolicyViolationEventDisposition;
	readonly statusCode: number;
	readonly lineNumber: number;
	readonly columnNumber: number;
}

export interface SecurityPolicyViolationEventConstructor extends Function {
	new (type: string, eventInitDict?: SecurityPolicyViolationEventInit): SecurityPolicyViolationEvent;
	readonly prototype: SecurityPolicyViolationEvent;
}

export interface EXT_blend_minmax {

}

export interface EXT_blend_minmaxConstructor extends Function {
	readonly prototype: EXT_blend_minmax;
}

export interface EXT_color_buffer_float {

}

export interface EXT_color_buffer_floatConstructor extends Function {
	readonly prototype: EXT_color_buffer_float;
}

export interface EXT_color_buffer_half_float {

}

export interface EXT_color_buffer_half_floatConstructor extends Function {
	readonly prototype: EXT_color_buffer_half_float;
}

export interface EXT_disjoint_timer_query_webgl2 {
	queryCounterEXT(query: WebGLQuery, target: number): void;
}

export interface EXT_disjoint_timer_query_webgl2Constructor extends Function {
	readonly prototype: EXT_disjoint_timer_query_webgl2;
}

export interface EXT_float_blend {

}

export interface EXT_float_blendConstructor extends Function {
	readonly prototype: EXT_float_blend;
}

export interface EXT_frag_depth {

}

export interface EXT_frag_depthConstructor extends Function {
	readonly prototype: EXT_frag_depth;
}

export interface EXT_sRGB {

}

export interface EXT_sRGBConstructor extends Function {
	readonly prototype: EXT_sRGB;
}

export interface EXT_shader_texture_lod {

}

export interface EXT_shader_texture_lodConstructor extends Function {
	readonly prototype: EXT_shader_texture_lod;
}

export interface EXT_texture_compression_bptc {

}

export interface EXT_texture_compression_bptcConstructor extends Function {
	readonly prototype: EXT_texture_compression_bptc;
}

export interface EXT_texture_compression_rgtc {

}

export interface EXT_texture_compression_rgtcConstructor extends Function {
	readonly prototype: EXT_texture_compression_rgtc;
}

export interface EXT_texture_filter_anisotropic {

}

export interface EXT_texture_filter_anisotropicConstructor extends Function {
	readonly prototype: EXT_texture_filter_anisotropic;
}

export interface EXT_texture_norm16 {

}

export interface EXT_texture_norm16Constructor extends Function {
	readonly prototype: EXT_texture_norm16;
}

export interface Blob {
	readonly size: number;
	readonly type: string;
	slice(start?: number, end?: number, contentType?: string): Blob;
	stream(): ReadableStream;
	text(): Promise<string>;
	arrayBuffer(): Promise<ArrayBuffer>;
	textStream?(): ReadableStream;
	bytes?(): Promise<Uint8Array>;
}

export interface BlobConstructor extends Function {
	new (blobParts?: Iterable<ArrayBuffer | ArrayBufferView | Blob | string | URL>, options?: BlobPropertyBag): Blob;
	readonly prototype: Blob;
}

export interface File extends Blob {
	readonly name: string;
	readonly lastModified: number;
	readonly webkitRelativePath?: string;
}

export interface FileConstructor extends Function {
	new (fileBits: Iterable<ArrayBuffer | ArrayBufferView | Blob | string | URL>, fileName: string | URL, options?: FilePropertyBag): File;
	readonly prototype: File;
}

export interface FileList {
	item(index: number): File | null;
	readonly length: number;
}

export interface FileListConstructor extends Function {
	readonly prototype: FileList;
}

export interface FileReader extends EventTarget {
	readAsArrayBuffer(blob: Blob): void;
	readAsBinaryString(blob: Blob): void;
	readAsText(blob: Blob, encoding?: string): void;
	readAsDataURL(blob: Blob): void;
	abort(): void;
	readonly readyState: number;
	readonly result: unknown;
	readonly error: DOMException | null;
	onloadstart: unknown;
	onprogress: unknown;
	onload: unknown;
	onabort: unknown;
	onerror: unknown;
	onloadend: unknown;
}

export interface FileReaderConstructor extends Function {
	new (): FileReader;
	readonly prototype: FileReader;
}

export interface FileReaderSync {
	readAsArrayBuffer(blob: Blob): ArrayBuffer;
	readAsBinaryString(blob: Blob): string;
	readAsText(blob: Blob, encoding?: string): string;
	readAsDataURL(blob: Blob): string;
}

export interface FileReaderSyncConstructor extends Function {
	new (): FileReaderSync;
	readonly prototype: FileReaderSync;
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

