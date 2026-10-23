// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Credential } from "./part-004.ts";
import type { Event, EventTarget, Node } from "./part-008.ts";
import type { Document, DocumentFragment } from "./part-009.ts";
import type { DOMTokenList, Element } from "./part-010.ts";
import type { DOMRect, DOMRectReadOnly } from "./part-013.ts";
import type { HTMLElement } from "./part-014.ts";
import type { PerformanceEntry } from "./part-025.ts";
import type { ReadableStream, WritableStream } from "./part-028.ts";
import type { URL } from "./part-029.ts";
import type { DOMException } from "./part-035.ts";
import type { CharacterBoundsUpdateEventInit, ColorSelectionOptions, ColorSelectionResult } from "./part-041.ts";
import type { EditContextInit, FileSystemFlags } from "./part-043.ts";
import type { IdentityCredentialDisconnectOptions, IdentityCredentialErrorInit, IdentityProviderConfig, IdentityResolveOptions, IdentityUserInfo } from "./part-046.ts";
import type { MediaEncryptedEventInit, MediaKeyMessageEventInit, MediaKeyMessageType, MediaKeySessionClosedReason, MediaKeySessionType, MediaKeyStatus, MediaKeySystemConfiguration, MediaKeysPolicy } from "./part-047.ts";
import type { TextDecodeOptions, TextDecoderOptions, TextEncoderEncodeIntoResult, TextFormatInit, TextFormatUpdateEventInit, TextUpdateEventInit } from "./part-053.ts";
import type { UnderlineStyle, UnderlineThickness } from "./part-054.ts";

export interface XSLTProcessor {
	importStylesheet(style: Node): void;
	transformToFragment(source: Node, output: Document): DocumentFragment;
	transformToDocument(source: Node): Document;
	setParameter(namespaceURI: string, localName: string, value: unknown): void;
	getParameter(namespaceURI: string, localName: string): unknown;
	removeParameter(namespaceURI: string, localName: string): void;
	clearParameters(): void;
	reset(): void;
}

export interface XSLTProcessorConstructor extends Function {
	new (): XSLTProcessor;
	readonly prototype: XSLTProcessor;
}

export interface EditContext extends EventTarget {
	updateText(rangeStart: number, rangeEnd: number, text: string): void;
	updateSelection(start: number, end: number): void;
	updateControlBounds(controlBounds: DOMRect): void;
	updateSelectionBounds(selectionBounds: DOMRect): void;
	updateCharacterBounds(rangeStart: number, characterBounds: Iterable<DOMRect>): void;
	attachedElements(): Iterable<HTMLElement>;
	readonly text: string;
	readonly selectionStart: number;
	readonly selectionEnd: number;
	readonly characterBoundsRangeStart: number;
	characterBounds(): Iterable<DOMRect>;
	ontextupdate: unknown;
	ontextformatupdate: unknown;
	oncharacterboundsupdate: unknown;
	oncompositionstart: unknown;
	oncompositionend: unknown;
}

export interface EditContextConstructor extends Function {
	new (options?: EditContextInit): EditContext;
	readonly prototype: EditContext;
}

export interface TextUpdateEvent extends Event {
	readonly updateRangeStart: number;
	readonly updateRangeEnd: number;
	readonly text: string;
	readonly selectionStart: number;
	readonly selectionEnd: number;
}

export interface TextUpdateEventConstructor extends Function {
	new (type: string, options?: TextUpdateEventInit): TextUpdateEvent;
	readonly prototype: TextUpdateEvent;
}

export interface TextFormat {
	readonly rangeStart: number;
	readonly rangeEnd: number;
	readonly underlineStyle: UnderlineStyle;
	readonly underlineThickness: UnderlineThickness;
}

export interface TextFormatConstructor extends Function {
	new (options?: TextFormatInit): TextFormat;
	readonly prototype: TextFormat;
}

export interface TextFormatUpdateEvent extends Event {
	getTextFormats(): Iterable<TextFormat>;
}

export interface TextFormatUpdateEventConstructor extends Function {
	new (type: string, options?: TextFormatUpdateEventInit): TextFormatUpdateEvent;
	readonly prototype: TextFormatUpdateEvent;
}

export interface CharacterBoundsUpdateEvent extends Event {
	readonly rangeStart: number;
	readonly rangeEnd: number;
}

export interface CharacterBoundsUpdateEventConstructor extends Function {
	new (type: string, options?: CharacterBoundsUpdateEventInit): CharacterBoundsUpdateEvent;
	readonly prototype: CharacterBoundsUpdateEvent;
}

export interface RestrictionTarget {

}

export interface RestrictionTargetConstructor extends Function {
	readonly prototype: RestrictionTarget;
	fromElement(element: Element): Promise<RestrictionTarget>;
}

export interface PerformanceElementTiming extends PerformanceEntry {
	readonly renderTime: number;
	readonly loadTime: number;
	readonly intersectionRect: DOMRectReadOnly;
	readonly identifier: string;
	readonly naturalWidth: number;
	readonly naturalHeight: number;
	readonly id: string;
	readonly element: Element | null;
	readonly url: string;
	toJSON(): unknown;
	readonly paintTime?: number;
	readonly presentationTime?: number | null;
}

export interface PerformanceElementTimingConstructor extends Function {
	readonly prototype: PerformanceElementTiming;
}

export interface TextDecoder {
	decode(input?: ArrayBufferLike | ArrayBufferView, options?: TextDecodeOptions): string;
	readonly encoding: string;
	readonly fatal: boolean;
	readonly ignoreBOM: boolean;
}

export interface TextDecoderConstructor extends Function {
	new (label?: string, options?: TextDecoderOptions): TextDecoder;
	readonly prototype: TextDecoder;
}

export interface TextEncoder {
	encode(input?: string | URL): Uint8Array;
	encodeInto(source: string | URL, destination: Uint8Array): TextEncoderEncodeIntoResult;
	readonly encoding: string;
}

export interface TextEncoderConstructor extends Function {
	new (): TextEncoder;
	readonly prototype: TextEncoder;
}

export interface TextDecoderStream {
	readonly encoding: string;
	readonly fatal: boolean;
	readonly ignoreBOM: boolean;
	readonly readable: ReadableStream;
	readonly writable: WritableStream;
}

export interface TextDecoderStreamConstructor extends Function {
	new (label?: string, options?: TextDecoderOptions): TextDecoderStream;
	readonly prototype: TextDecoderStream;
}

export interface TextEncoderStream {
	readonly encoding: string;
	readonly readable: ReadableStream;
	readonly writable: WritableStream;
}

export interface TextEncoderStreamConstructor extends Function {
	new (): TextEncoderStream;
	readonly prototype: TextEncoderStream;
}

export interface MediaKeySystemAccess {
	readonly keySystem: string;
	getConfiguration(): MediaKeySystemConfiguration;
	createMediaKeys(): Promise<MediaKeys>;
}

export interface MediaKeySystemAccessConstructor extends Function {
	readonly prototype: MediaKeySystemAccess;
}

export interface MediaKeys {
	createSession(sessionType?: MediaKeySessionType): MediaKeySession;
	getStatusForPolicy?(policy?: MediaKeysPolicy): Promise<MediaKeyStatus>;
	setServerCertificate(serverCertificate: ArrayBuffer | ArrayBufferView): Promise<boolean>;
}

export interface MediaKeysConstructor extends Function {
	readonly prototype: MediaKeys;
}

export interface MediaKeySession extends EventTarget {
	readonly sessionId: string;
	readonly expiration: number;
	readonly closed: Promise<MediaKeySessionClosedReason>;
	readonly keyStatuses: MediaKeyStatusMap;
	onkeystatuseschange: unknown;
	onmessage: unknown;
	generateRequest(initDataType: string, initData: ArrayBuffer | ArrayBufferView): Promise<void>;
	load(sessionId: string): Promise<boolean>;
	update(response: ArrayBuffer | ArrayBufferView): Promise<void>;
	close(): Promise<void>;
	remove(): Promise<void>;
}

export interface MediaKeySessionConstructor extends Function {
	readonly prototype: MediaKeySession;
}

export interface MediaKeyStatusMap {
	keys(): IterableIterator<ArrayBuffer | ArrayBufferView>;
	values(): IterableIterator<MediaKeyStatus>;
	readonly size: number;
	has(keyId: ArrayBuffer | ArrayBufferView): boolean;
	get(keyId: ArrayBuffer | ArrayBufferView): MediaKeyStatus | undefined;
}

export interface MediaKeyStatusMapConstructor extends Function {
	readonly prototype: MediaKeyStatusMap;
}

export interface MediaKeyMessageEvent extends Event {
	readonly messageType: MediaKeyMessageType;
	readonly message: ArrayBuffer;
}

export interface MediaKeyMessageEventConstructor extends Function {
	new (type: string, eventInitDict: MediaKeyMessageEventInit): MediaKeyMessageEvent;
	readonly prototype: MediaKeyMessageEvent;
}

export interface MediaEncryptedEvent extends Event {
	readonly initDataType: string;
	readonly initData: ArrayBuffer | null;
}

export interface MediaEncryptedEventConstructor extends Function {
	new (type: string, eventInitDict?: MediaEncryptedEventInit): MediaEncryptedEvent;
	readonly prototype: MediaEncryptedEvent;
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

export interface EyeDropper {
	open(options?: ColorSelectionOptions): Promise<ColorSelectionResult>;
}

export interface EyeDropperConstructor extends Function {
	new (): EyeDropper;
	readonly prototype: EyeDropper;
}

export interface IdentityCredential extends Credential {
	readonly token: unknown;
	readonly isAutoSelected?: boolean;
	readonly configURL?: string;
}

export interface IdentityCredentialConstructor extends Function {
	readonly prototype: IdentityCredential;
	disconnect?(options: IdentityCredentialDisconnectOptions): Promise<void>;
}

export interface IdentityCredentialError extends DOMException {
	readonly error?: string;
	readonly url: string;
}

export interface IdentityCredentialErrorConstructor extends Function {
	new (message?: string, options?: IdentityCredentialErrorInit): IdentityCredentialError;
	readonly prototype: IdentityCredentialError;
}

export interface IdentityProvider {

}

export interface IdentityProviderConstructor extends Function {
	readonly prototype: IdentityProvider;
	close?(): void;
	resolve?(token: unknown, options?: IdentityResolveOptions): Promise<void>;
	getUserInfo(config: IdentityProviderConfig): Promise<Iterable<IdentityUserInfo>>;
}

export interface HTMLFencedFrameElement extends HTMLElement {
	config: FencedFrameConfig | null;
	width: string;
	height: string;
	readonly sandbox: DOMTokenList;
	allow: string;
}

export interface HTMLFencedFrameElementConstructor extends Function {
	readonly prototype: HTMLFencedFrameElement;
}

export interface FencedFrameConfig {

}

export interface FencedFrameConfigConstructor extends Function {
	readonly prototype: FencedFrameConfig;
}

