// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { UIEvent } from "./part-003.ts";
import type { USBDevice } from "./part-005.ts";
import type { CSSGroupingRule, CSSRule, MediaList } from "./part-008.ts";
import type { PerformanceEntry } from "./part-013.ts";
import type { Event, EventTarget, KeyboardLayoutMap } from "./part-021.ts";
import type { Document } from "./part-022.ts";
import type { Element } from "./part-023.ts";
import type { DOMMatrixReadOnly, DOMPointReadOnly, DOMRectReadOnly } from "./part-024.ts";
import type { ExtendableEvent } from "./part-025.ts";
import type { HTMLElement } from "./part-028.ts";
import type { Window } from "./part-033.ts";
import type { BackgroundSyncOptions } from "./part-040.ts";
import type { CompositionEventInit } from "./part-041.ts";
import type { IntersectionObserverEntryInit, IntersectionObserverInit, KeyboardEventInit } from "./part-046.ts";
import type { PaymentComplete, PaymentCompleteDetails, PaymentDetailsInit, PaymentMethodChangeEventInit, PaymentMethodData, PaymentOptions, PaymentRequestUpdateEventInit, PaymentShippingType, PaymentValidationErrors, PeriodicSyncEventInit } from "./part-049.ts";
import type { PictureInPictureEventInit } from "./part-050.ts";
import type { ScriptInvokerType, ScriptWindowAttribution, SecurePaymentConfirmationAvailability } from "./part-052.ts";
import type { USBConnectionEventInit, USBDeviceRequestOptions, USBTransferStatus } from "./part-054.ts";

export interface KeyboardEvent extends UIEvent {
	readonly key: string;
	readonly code?: string;
	readonly location: number;
	readonly ctrlKey: boolean;
	readonly shiftKey: boolean;
	readonly altKey: boolean;
	readonly metaKey: boolean;
	readonly repeat?: boolean;
	readonly isComposing?: boolean;
	getModifierState(keyArg: string): boolean;
	initKeyboardEvent?(typeArg: string, bubblesArg?: boolean, cancelableArg?: boolean, viewArg?: Window | null, keyArg?: string, locationArg?: number, ctrlKey?: boolean, altKey?: boolean, shiftKey?: boolean, metaKey?: boolean): void;
	readonly charCode: number;
	readonly keyCode: number;
}

export interface KeyboardEventConstructor extends Function {
	new (type: string, eventInitDict?: KeyboardEventInit): KeyboardEvent;
	readonly prototype: KeyboardEvent;
}

export interface CompositionEvent extends UIEvent {
	readonly data: string;
}

export interface CompositionEventConstructor extends Function {
	new (type: string, eventInitDict?: CompositionEventInit): CompositionEvent;
	readonly prototype: CompositionEvent;
}

export interface TextEvent extends UIEvent {
	readonly data: string;
	initTextEvent(type: string, bubbles?: boolean, cancelable?: boolean, view?: Window | null, data?: string): void;
}

export interface TextEventConstructor extends Function {
	readonly prototype: TextEvent;
}

export interface WEBGL_draw_buffers {
	drawBuffersWEBGL(buffers: Iterable<number>): void;
}

export interface WEBGL_draw_buffersConstructor extends Function {
	readonly prototype: WEBGL_draw_buffers;
}

export interface PerformanceLongAnimationFrameTiming extends PerformanceEntry {
	readonly startTime: number;
	readonly duration: number;
	readonly name: string;
	readonly entryType: string;
	readonly renderStart: number;
	readonly styleAndLayoutStart: number;
	readonly blockingDuration: number;
	readonly firstUIEventTimestamp: number;
	readonly scripts: Iterable<PerformanceScriptTiming>;
	toJSON(): unknown;
	readonly paintTime?: number;
	readonly presentationTime?: number | null;
}

export interface PerformanceLongAnimationFrameTimingConstructor extends Function {
	readonly prototype: PerformanceLongAnimationFrameTiming;
}

export interface PerformanceScriptTiming extends PerformanceEntry {
	readonly startTime: number;
	readonly duration: number;
	readonly name: string;
	readonly entryType: string;
	readonly invokerType: ScriptInvokerType;
	readonly invoker: string;
	readonly executionStart: number;
	readonly sourceURL: string;
	readonly sourceFunctionName: string;
	readonly sourceCharPosition: number;
	readonly pauseDuration: number;
	readonly forcedStyleAndLayoutDuration: number;
	readonly window: Window | null;
	readonly windowAttribution: ScriptWindowAttribution;
	toJSON(): unknown;
}

export interface PerformanceScriptTimingConstructor extends Function {
	readonly prototype: PerformanceScriptTiming;
}

export interface EXT_texture_filter_anisotropic {

}

export interface EXT_texture_filter_anisotropicConstructor extends Function {
	readonly prototype: EXT_texture_filter_anisotropic;
}

export interface EXT_color_buffer_float {

}

export interface EXT_color_buffer_floatConstructor extends Function {
	readonly prototype: EXT_color_buffer_float;
}

export interface HTMLModelElement extends HTMLElement {
	readonly ready: Promise<HTMLModelElement>;
	readonly boundingBoxCenter: DOMPointReadOnly;
	readonly boundingBoxExtents: DOMPointReadOnly;
	entityTransform: DOMMatrixReadOnly;
	environmentMap: string;
	readonly environmentMapReady: Promise<void>;
	stageMode: string;
}

export interface HTMLModelElementConstructor extends Function {
	readonly prototype: HTMLModelElement;
}

export interface PaymentRequest extends EventTarget {
	abort(): Promise<void>;
	canMakePayment?(): Promise<boolean>;
	readonly id?: string;
	readonly shippingAddress: unknown;
	readonly shippingOption: string | null;
	readonly shippingType?: PaymentShippingType | null;
	onshippingaddresschange: unknown;
	onshippingoptionchange: unknown;
	onpaymentmethodchange?: unknown;
}

export interface PaymentRequestConstructor extends Function {
	new (methodData: Iterable<PaymentMethodData>, details: PaymentDetailsInit, options?: PaymentOptions): PaymentRequest;
	readonly prototype: PaymentRequest;
	securePaymentConfirmationAvailability?(): Promise<SecurePaymentConfirmationAvailability>;
	getSecurePaymentConfirmationCapabilities?(): Promise<Record<string, boolean>>;
}

export interface PaymentResponse extends EventTarget {
	toJSON?(): unknown;
	readonly requestId?: string;
	readonly methodName: string;
	readonly details: unknown;
	readonly shippingAddress: unknown;
	readonly shippingOption: string | null;
	readonly payerName?: string | null;
	readonly payerEmail: string | null;
	readonly payerPhone: string | null;
	complete(result?: PaymentComplete, details?: PaymentCompleteDetails): Promise<void>;
	retry?(errorFields?: PaymentValidationErrors): Promise<void>;
	onpayerdetailchange?: unknown;
}

export interface PaymentResponseConstructor extends Function {
	readonly prototype: PaymentResponse;
}

export interface PaymentMethodChangeEvent extends PaymentRequestUpdateEvent {
	readonly methodName: string;
	readonly methodDetails: unknown;
}

export interface PaymentMethodChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: PaymentMethodChangeEventInit): PaymentMethodChangeEvent;
	readonly prototype: PaymentMethodChangeEvent;
}

export interface PaymentRequestUpdateEvent extends Event {

}

export interface PaymentRequestUpdateEventConstructor extends Function {
	new (type: string, eventInitDict?: PaymentRequestUpdateEventInit): PaymentRequestUpdateEvent;
	readonly prototype: PaymentRequestUpdateEvent;
}

export interface PictureInPictureWindow extends EventTarget {
	readonly width: number;
	readonly height: number;
	onresize: unknown;
}

export interface PictureInPictureWindowConstructor extends Function {
	readonly prototype: PictureInPictureWindow;
}

export interface PictureInPictureEvent extends Event {
	readonly pictureInPictureWindow: PictureInPictureWindow;
}

export interface PictureInPictureEventConstructor extends Function {
	new (type: string, eventInitDict: PictureInPictureEventInit): PictureInPictureEvent;
	readonly prototype: PictureInPictureEvent;
}

export interface RestrictionTarget {

}

export interface RestrictionTargetConstructor extends Function {
	readonly prototype: RestrictionTarget;
	fromElement(element: Element): Promise<RestrictionTarget>;
}

export interface CSSLayerBlockRule extends CSSGroupingRule {
	readonly name: string;
}

export interface CSSLayerBlockRuleConstructor extends Function {
	readonly prototype: CSSLayerBlockRule;
}

export interface CSSLayerStatementRule extends CSSRule {
	readonly nameList: Iterable<string>;
}

export interface CSSLayerStatementRuleConstructor extends Function {
	readonly prototype: CSSLayerStatementRule;
}

export interface CSSConditionRule extends CSSGroupingRule {
	readonly conditionText: string;
}

export interface CSSConditionRuleConstructor extends Function {
	readonly prototype: CSSConditionRule;
}

export interface CSSMediaRule extends CSSConditionRule {
	readonly media: MediaList;
}

export interface CSSMediaRuleConstructor extends Function {
	readonly prototype: CSSMediaRule;
}

export interface CSSSupportsRule extends CSSConditionRule {

}

export interface CSSSupportsRuleConstructor extends Function {
	readonly prototype: CSSSupportsRule;
}

export interface PeriodicSyncManager {
	register(tag: string, options?: BackgroundSyncOptions): Promise<void>;
	getTags(): Promise<Iterable<string>>;
	unregister(tag: string): Promise<void>;
}

export interface PeriodicSyncManagerConstructor extends Function {
	readonly prototype: PeriodicSyncManager;
}

export interface PeriodicSyncEvent extends ExtendableEvent {
	readonly tag: string;
}

export interface PeriodicSyncEventConstructor extends Function {
	new (type: string, init: PeriodicSyncEventInit): PeriodicSyncEvent;
	readonly prototype: PeriodicSyncEvent;
}

export interface Keyboard extends EventTarget {
	lock(keyCodes?: Iterable<string>): Promise<void>;
	unlock(): void;
	getLayoutMap?(): Promise<KeyboardLayoutMap>;
}

export interface KeyboardConstructor extends Function {
	readonly prototype: Keyboard;
}

export interface IntersectionObserver {
	readonly root: Element | Document | null;
	readonly rootMargin: string;
	readonly scrollMargin?: string;
	readonly thresholds: Iterable<number>;
	readonly delay?: number;
	readonly trackVisibility?: boolean;
	observe(target: Element): void;
	unobserve(target: Element): void;
	disconnect(): void;
	takeRecords(): Iterable<IntersectionObserverEntry>;
}

export interface IntersectionObserverConstructor extends Function {
	new (callback: Function, options?: IntersectionObserverInit): IntersectionObserver;
	readonly prototype: IntersectionObserver;
}

export interface IntersectionObserverEntry {
	readonly time: number;
	readonly rootBounds: DOMRectReadOnly | null;
	readonly boundingClientRect: DOMRectReadOnly;
	readonly intersectionRect: DOMRectReadOnly;
	readonly isIntersecting: boolean;
	readonly isVisible?: boolean;
	readonly intersectionRatio: number;
	readonly target: Element;
}

export interface IntersectionObserverEntryConstructor extends Function {
	new (intersectionObserverEntryInit: IntersectionObserverEntryInit): IntersectionObserverEntry;
	readonly prototype: IntersectionObserverEntry;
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

