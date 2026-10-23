// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { CSSNumericValue } from "./part-006.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { Element } from "./part-010.ts";
import type { DOMRect, FileSystemHandle } from "./part-013.ts";
import type { PerformanceEntry } from "./part-025.ts";
import type { ExtendableEvent, WindowClient } from "./part-027.ts";
import type { URL } from "./part-029.ts";
import type { AddressInit } from "./part-039.ts";
import type { AnimationPlayState, AnimationPlaybackEventInit, AnimationReplaceState } from "./part-040.ts";
import type { CompositeOperation, ComputedEffectTiming } from "./part-041.ts";
import type { DocumentTimelineOptions } from "./part-042.ts";
import type { EffectTiming } from "./part-043.ts";
import type { IterationCompositeOperation, KeyframeEffectOptions } from "./part-046.ts";
import type { LockManagerSnapshot, LockOptions } from "./part-047.ts";
import type { OptionalEffectTiming, PaymentDelegation, PaymentDetailsModifier, PaymentMethodData, PaymentRequestDetailsUpdate, PaymentRequestEventInit, PaymentShippingOption, PerformanceMarkOptions } from "./part-049.ts";
import type { URLPatternInit, URLPatternOptions, URLPatternResult, USBConnectionEventInit, USBControlTransferParameters, USBDeviceRequestOptions, USBDirection, USBEndpointType, USBTransferStatus } from "./part-054.ts";

export interface URLPattern {
	test(input?: string | URL | URLPatternInit, baseURL?: string | URL): boolean;
	exec(input?: string | URL | URLPatternInit, baseURL?: string | URL): URLPatternResult | null;
	readonly protocol: string;
	readonly username: string;
	readonly password: string;
	readonly hostname: string;
	readonly port: string;
	readonly pathname: string;
	readonly search: string;
	readonly hash: string;
	readonly hasRegExpGroups?: boolean;
}

export interface URLPatternConstructor extends Function {
	new (input: string | URL | URLPatternInit, baseURL: string | URL, options?: URLPatternOptions): URLPattern;
	new (input?: string | URL | URLPatternInit, options?: URLPatternOptions): URLPattern;
	readonly prototype: URLPattern;
}

export interface USB extends EventTarget {
	onconnect: unknown;
	ondisconnect: unknown;
	getDevices(): Promise<Iterable<USBDevice>>;
	requestDevice(options: USBDeviceRequestOptions): Promise<USBDevice>;
}

export interface USBConstructor extends Function {
	readonly prototype: USB;
}

export interface USBConnectionEvent extends Event {
	readonly device: USBDevice;
}

export interface USBConnectionEventConstructor extends Function {
	new (type: string, eventInitDict: USBConnectionEventInit): USBConnectionEvent;
	readonly prototype: USBConnectionEvent;
}

export interface USBInTransferResult {
	readonly data: DataView | null;
	readonly status: USBTransferStatus;
}

export interface USBInTransferResultConstructor extends Function {
	new (status: USBTransferStatus, data?: unknown): USBInTransferResult;
	readonly prototype: USBInTransferResult;
}

export interface USBOutTransferResult {
	readonly bytesWritten: number;
	readonly status: USBTransferStatus;
}

export interface USBOutTransferResultConstructor extends Function {
	new (status: USBTransferStatus, bytesWritten?: number): USBOutTransferResult;
	readonly prototype: USBOutTransferResult;
}

export interface USBIsochronousInTransferPacket {
	readonly data: DataView | null;
	readonly status: USBTransferStatus;
}

export interface USBIsochronousInTransferPacketConstructor extends Function {
	new (status: USBTransferStatus, data?: unknown): USBIsochronousInTransferPacket;
	readonly prototype: USBIsochronousInTransferPacket;
}

export interface USBIsochronousInTransferResult {
	readonly data: DataView | null;
	readonly packets: Iterable<USBIsochronousInTransferPacket>;
}

export interface USBIsochronousInTransferResultConstructor extends Function {
	new (packets: Iterable<USBIsochronousInTransferPacket>, data?: unknown): USBIsochronousInTransferResult;
	readonly prototype: USBIsochronousInTransferResult;
}

export interface USBIsochronousOutTransferPacket {
	readonly bytesWritten: number;
	readonly status: USBTransferStatus;
}

export interface USBIsochronousOutTransferPacketConstructor extends Function {
	new (status: USBTransferStatus, bytesWritten?: number): USBIsochronousOutTransferPacket;
	readonly prototype: USBIsochronousOutTransferPacket;
}

export interface USBIsochronousOutTransferResult {
	readonly packets: Iterable<USBIsochronousOutTransferPacket>;
}

export interface USBIsochronousOutTransferResultConstructor extends Function {
	new (packets: Iterable<USBIsochronousOutTransferPacket>): USBIsochronousOutTransferResult;
	readonly prototype: USBIsochronousOutTransferResult;
}

export interface USBDevice {
	readonly usbVersionMajor: number;
	readonly usbVersionMinor: number;
	readonly usbVersionSubminor: number;
	readonly deviceClass: number;
	readonly deviceSubclass: number;
	readonly deviceProtocol: number;
	readonly vendorId: number;
	readonly productId: number;
	readonly deviceVersionMajor: number;
	readonly deviceVersionMinor: number;
	readonly deviceVersionSubminor: number;
	readonly manufacturerName: string | null;
	readonly productName: string | null;
	readonly serialNumber: string | null;
	readonly configuration: USBConfiguration | null;
	readonly configurations: Iterable<USBConfiguration>;
	readonly opened: boolean;
	open(): Promise<void>;
	close(): Promise<void>;
	forget?(): Promise<void>;
	selectConfiguration(configurationValue: number): Promise<void>;
	claimInterface(interfaceNumber: number): Promise<void>;
	releaseInterface(interfaceNumber: number): Promise<void>;
	selectAlternateInterface(interfaceNumber: number, alternateSetting: number): Promise<void>;
	controlTransferIn(setup: USBControlTransferParameters, length: number): Promise<USBInTransferResult>;
	controlTransferOut(setup: USBControlTransferParameters, data?: ArrayBuffer | ArrayBufferView): Promise<USBOutTransferResult>;
	clearHalt(direction: USBDirection, endpointNumber: number): Promise<void>;
	transferIn(endpointNumber: number, length: number): Promise<USBInTransferResult>;
	transferOut(endpointNumber: number, data: ArrayBuffer | ArrayBufferView): Promise<USBOutTransferResult>;
	isochronousTransferIn(endpointNumber: number, packetLengths: Iterable<number>): Promise<USBIsochronousInTransferResult>;
	isochronousTransferOut(endpointNumber: number, data: ArrayBuffer | ArrayBufferView, packetLengths: Iterable<number>): Promise<USBIsochronousOutTransferResult>;
	reset(): Promise<void>;
}

export interface USBDeviceConstructor extends Function {
	readonly prototype: USBDevice;
}

export interface USBConfiguration {
	readonly configurationValue: number;
	readonly configurationName: string | null;
	readonly interfaces: Iterable<USBInterface>;
}

export interface USBConfigurationConstructor extends Function {
	new (device: USBDevice, configurationValue: number): USBConfiguration;
	readonly prototype: USBConfiguration;
}

export interface USBInterface {
	readonly interfaceNumber: number;
	readonly alternate: USBAlternateInterface;
	readonly alternates: Iterable<USBAlternateInterface>;
	readonly claimed: boolean;
}

export interface USBInterfaceConstructor extends Function {
	new (configuration: USBConfiguration, interfaceNumber: number): USBInterface;
	readonly prototype: USBInterface;
}

export interface USBAlternateInterface {
	readonly alternateSetting: number;
	readonly interfaceClass: number;
	readonly interfaceSubclass: number;
	readonly interfaceProtocol: number;
	readonly interfaceName: string | null;
	readonly endpoints: Iterable<USBEndpoint>;
}

export interface USBAlternateInterfaceConstructor extends Function {
	new (deviceInterface: USBInterface, alternateSetting: number): USBAlternateInterface;
	readonly prototype: USBAlternateInterface;
}

export interface USBEndpoint {
	readonly endpointNumber: number;
	readonly direction: USBDirection;
	readonly type: USBEndpointType;
	readonly packetSize: number;
}

export interface USBEndpointConstructor extends Function {
	new (alternate: USBAlternateInterface, endpointNumber: number, direction: USBDirection): USBEndpoint;
	readonly prototype: USBEndpoint;
}

export interface PerformanceMark extends PerformanceEntry {
	readonly detail: unknown;
}

export interface PerformanceMarkConstructor extends Function {
	new (markName: string, markOptions?: PerformanceMarkOptions): PerformanceMark;
	readonly prototype: PerformanceMark;
}

export interface PerformanceMeasure extends PerformanceEntry {
	readonly detail: unknown;
}

export interface PerformanceMeasureConstructor extends Function {
	readonly prototype: PerformanceMeasure;
}

export interface VirtualKeyboard extends EventTarget {
	show(): void;
	hide(): void;
	readonly boundingRect: DOMRect;
	overlaysContent: boolean;
	ongeometrychange: unknown;
}

export interface VirtualKeyboardConstructor extends Function {
	readonly prototype: VirtualKeyboard;
}

export interface AnimationTimeline {
	readonly currentTime: number | CSSNumericValue | null;
	readonly duration?: number | CSSNumericValue | null;
}

export interface AnimationTimelineConstructor extends Function {
	readonly prototype: AnimationTimeline;
}

export interface DocumentTimeline extends AnimationTimeline {

}

export interface DocumentTimelineConstructor extends Function {
	new (options?: DocumentTimelineOptions): DocumentTimeline;
	readonly prototype: DocumentTimeline;
}

export interface Animation extends EventTarget {
	id: string;
	effect: AnimationEffect | null;
	timeline: AnimationTimeline | null;
	playbackRate: number;
	readonly playState: AnimationPlayState;
	readonly replaceState: AnimationReplaceState;
	readonly pending: boolean;
	readonly ready: Promise<Animation>;
	readonly finished: Promise<Animation>;
	onfinish: unknown;
	oncancel: unknown;
	onremove: unknown;
	cancel(): void;
	finish(): void;
	play(): void;
	pause(): void;
	updatePlaybackRate(playbackRate: number): void;
	reverse(): void;
	persist(): void;
	commitStyles(): void;
	startTime: number | CSSNumericValue | null;
	currentTime: number | CSSNumericValue | null;
	readonly overallProgress?: number | null;
}

export interface AnimationConstructor extends Function {
	new (effect?: AnimationEffect | null, timeline?: AnimationTimeline | null): Animation;
	readonly prototype: Animation;
}

export interface AnimationEffect {
	getTiming(): EffectTiming;
	getComputedTiming(): ComputedEffectTiming;
	updateTiming(timing?: OptionalEffectTiming): void;
}

export interface AnimationEffectConstructor extends Function {
	readonly prototype: AnimationEffect;
}

export interface KeyframeEffect extends AnimationEffect {
	target: Element | null;
	pseudoElement: string | null;
	composite: CompositeOperation;
	getKeyframes(): Iterable<unknown>;
	setKeyframes(keyframes: unknown): void;
	iterationComposite?: IterationCompositeOperation;
}

export interface KeyframeEffectConstructor extends Function {
	new (target: Element | null, keyframes: unknown, options?: number | KeyframeEffectOptions): KeyframeEffect;
	new (source: KeyframeEffect): KeyframeEffect;
	readonly prototype: KeyframeEffect;
}

export interface AnimationPlaybackEvent extends Event {
	readonly currentTime: number | CSSNumericValue | null;
	readonly timelineTime: number | CSSNumericValue | null;
}

export interface AnimationPlaybackEventConstructor extends Function {
	new (type: string, eventInitDict?: AnimationPlaybackEventInit): AnimationPlaybackEvent;
	readonly prototype: AnimationPlaybackEvent;
}

export interface LaunchParams {
	readonly targetURL?: string | null;
	readonly files: Iterable<FileSystemHandle>;
}

export interface LaunchParamsConstructor extends Function {
	readonly prototype: LaunchParams;
}

export interface LaunchQueue {
	setConsumer(consumer: Function): void;
}

export interface LaunchQueueConstructor extends Function {
	readonly prototype: LaunchQueue;
}

export interface PaymentManager {
	userHint: string;
	enableDelegations?(delegations: Iterable<PaymentDelegation>): Promise<void>;
}

export interface PaymentManagerConstructor extends Function {
	readonly prototype: PaymentManager;
}

export interface CanMakePaymentEvent extends ExtendableEvent {

}

export interface CanMakePaymentEventConstructor extends Function {
	new (type: string): CanMakePaymentEvent;
	readonly prototype: CanMakePaymentEvent;
}

export interface PaymentRequestEvent extends ExtendableEvent {
	readonly topOrigin: string;
	readonly paymentRequestOrigin: string;
	readonly paymentRequestId: string;
	readonly methodData: Iterable<PaymentMethodData>;
	readonly total: unknown;
	readonly modifiers: Iterable<PaymentDetailsModifier>;
	readonly paymentOptions?: unknown;
	readonly shippingOptions?: Iterable<PaymentShippingOption> | null;
	openWindow(url: string | URL): Promise<WindowClient | null>;
	changePaymentMethod?(methodName: string, methodDetails?: unknown): Promise<PaymentRequestDetailsUpdate | null>;
	changeShippingAddress?(shippingAddress?: AddressInit): Promise<PaymentRequestDetailsUpdate | null>;
	changeShippingOption?(shippingOption: string): Promise<PaymentRequestDetailsUpdate | null>;
}

export interface PaymentRequestEventConstructor extends Function {
	new (type: string, eventInitDict?: PaymentRequestEventInit): PaymentRequestEvent;
	readonly prototype: PaymentRequestEvent;
}

export interface LockManager {
	request(name: string, callback: Function): Promise<unknown>;
	request(name: string, options: LockOptions, callback: Function): Promise<unknown>;
	query(): Promise<LockManagerSnapshot>;
}

export interface LockManagerConstructor extends Function {
	readonly prototype: LockManager;
}

