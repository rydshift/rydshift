// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Blob } from "./part-000.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { HTMLFormElement } from "./part-017.ts";
import type { DataTransfer } from "./part-019.ts";
import type { ExtendableEvent } from "./part-027.ts";
import type { ReadableStream, WritableStream } from "./part-028.ts";
import type { URL } from "./part-029.ts";
import type { ClipboardChangeEventInit, ClipboardEventInit, ClipboardUnsanitizedFormats, CompressionFormat } from "./part-041.ts";
import type { ContactInfo, ContactProperty, ContactsSelectOptions, ContentDescription, ContentIndexEventInit, CookieChangeEventInit, CookieInit, CookieListItem, CookieStoreDeleteOptions, CookieStoreGetOptions, CredentialCreationOptions, CredentialRequestOptions } from "./part-042.ts";
import type { ExtendableCookieChangeEventInit } from "./part-043.ts";
import type { PasswordCredentialData } from "./part-049.ts";
import type { PresentationStyle, PressureObserverOptions, PressureSource, PressureState } from "./part-050.ts";
import type { RequestDeviceOptions } from "./part-052.ts";
import type { SyncEventInit } from "./part-053.ts";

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

export interface BatteryManager extends EventTarget {
	readonly charging: boolean;
	readonly chargingTime?: number;
	readonly dischargingTime?: number;
	readonly level: number;
	onchargingchange: unknown;
	onchargingtimechange: unknown;
	ondischargingtimechange: unknown;
	onlevelchange: unknown;
}

export interface BatteryManagerConstructor extends Function {
	readonly prototype: BatteryManager;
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

export interface ClipboardEvent extends Event {
	readonly clipboardData: DataTransfer | null;
}

export interface ClipboardEventConstructor extends Function {
	new (type: string, eventInitDict?: ClipboardEventInit): ClipboardEvent;
	readonly prototype: ClipboardEvent;
}

export interface ClipboardChangeEvent extends Event {
	readonly types: Iterable<string>;
	readonly changeId: unknown;
}

export interface ClipboardChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: ClipboardChangeEventInit): ClipboardChangeEvent;
	readonly prototype: ClipboardChangeEvent;
}

export interface ClipboardItem {
	readonly presentationStyle?: PresentationStyle;
	readonly types: Iterable<string>;
	getType(type: string): Promise<Blob>;
}

export interface ClipboardItemConstructor extends Function {
	readonly prototype: ClipboardItem;
	supports?(type: string): boolean;
}

export interface Clipboard extends EventTarget {
	read?(formats?: ClipboardUnsanitizedFormats): Promise<Iterable<ClipboardItem>>;
	readText?(): Promise<string>;
	write?(data: Iterable<ClipboardItem>): Promise<void>;
	writeText(data: string): Promise<void>;
}

export interface ClipboardConstructor extends Function {
	readonly prototype: Clipboard;
}

export interface CompressionStream {
	readonly readable: ReadableStream;
	readonly writable: WritableStream;
}

export interface CompressionStreamConstructor extends Function {
	new (format: CompressionFormat): CompressionStream;
	readonly prototype: CompressionStream;
}

export interface DecompressionStream {
	readonly readable: ReadableStream;
	readonly writable: WritableStream;
}

export interface DecompressionStreamConstructor extends Function {
	new (format: CompressionFormat): DecompressionStream;
	readonly prototype: DecompressionStream;
}

export interface PressureObserver {
	observe(source: PressureSource, options?: PressureObserverOptions): Promise<void>;
	unobserve(source: PressureSource): void;
	disconnect(): void;
	takeRecords(): Iterable<PressureRecord>;
}

export interface PressureObserverConstructor extends Function {
	new (callback: Function): PressureObserver;
	readonly prototype: PressureObserver;
	readonly knownSources: Iterable<PressureSource>;
}

export interface PressureRecord {
	readonly source: PressureSource;
	readonly state: PressureState;
	readonly time: number;
	toJSON(): unknown;
}

export interface PressureRecordConstructor extends Function {
	readonly prototype: PressureRecord;
}

export interface ContactAddress {
	toJSON(): unknown;
	readonly city: string;
	readonly country: string;
	readonly dependentLocality: string;
	readonly organization: string;
	readonly phone: string;
	readonly postalCode: string;
	readonly recipient: string;
	readonly region: string;
	readonly sortingCode: string;
	readonly addressLine: Iterable<string>;
}

export interface ContactAddressConstructor extends Function {
	readonly prototype: ContactAddress;
}

export interface ContactsManager {
	getProperties(): Promise<Iterable<ContactProperty>>;
	select(properties: Iterable<ContactProperty>, options?: ContactsSelectOptions): Promise<Iterable<ContactInfo>>;
}

export interface ContactsManagerConstructor extends Function {
	readonly prototype: ContactsManager;
}

export interface ContentIndex {
	add(description: ContentDescription): Promise<void>;
	delete(id: string): Promise<void>;
	getAll(): Promise<Iterable<ContentDescription>>;
}

export interface ContentIndexConstructor extends Function {
	readonly prototype: ContentIndex;
}

export interface ContentIndexEvent extends ExtendableEvent {
	readonly id: string;
}

export interface ContentIndexEventConstructor extends Function {
	new (type: string, init: ContentIndexEventInit): ContentIndexEvent;
	readonly prototype: ContentIndexEvent;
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

export interface CookieChangeEvent extends Event {
	readonly changed: Iterable<CookieListItem>;
	readonly deleted: Iterable<CookieListItem>;
}

export interface CookieChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: CookieChangeEventInit): CookieChangeEvent;
	readonly prototype: CookieChangeEvent;
}

export interface ExtendableCookieChangeEvent extends ExtendableEvent {
	readonly changed: Iterable<CookieListItem>;
	readonly deleted: Iterable<CookieListItem>;
}

export interface ExtendableCookieChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: ExtendableCookieChangeEventInit): ExtendableCookieChangeEvent;
	readonly prototype: ExtendableCookieChangeEvent;
}

export interface CrashReportContext {
	initialize(length: number): Promise<void>;
	set(key: string, value: string): void;
	delete(key: string): void;
}

export interface CrashReportContextConstructor extends Function {
	readonly prototype: CrashReportContext;
}

export interface Credential {
	readonly id: string;
	readonly type: string;
}

export interface CredentialConstructor extends Function {
	readonly prototype: Credential;
	isConditionalMediationAvailable?(): Promise<boolean>;
}

export interface CredentialsContainer {
	get(options?: CredentialRequestOptions): Promise<Credential | null>;
	store(credential: Credential): Promise<void>;
	create(options?: CredentialCreationOptions): Promise<Credential | null>;
	preventSilentAccess(): Promise<void>;
}

export interface CredentialsContainerConstructor extends Function {
	readonly prototype: CredentialsContainer;
}

export interface PasswordCredential extends Credential {
	readonly password?: string;
	readonly name: string;
	readonly iconURL: string;
}

export interface PasswordCredentialConstructor extends Function {
	new (form: HTMLFormElement): PasswordCredential;
	new (data: PasswordCredentialData): PasswordCredential;
	readonly prototype: PasswordCredential;
}

