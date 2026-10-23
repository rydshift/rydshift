// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { AbortSignal, Event, EventTarget } from "./part-008.ts";
import type { Sensor } from "./part-013.ts";
import type { DOMMatrix } from "./part-014.ts";
import type { MouseEvent } from "./part-026.ts";
import type { ExtendableEvent } from "./part-027.ts";
import type { BackgroundSyncOptions } from "./part-041.ts";
import type { DeviceMotionEventInit, DeviceOrientationEventInit } from "./part-042.ts";
import type { NotificationAction, NotificationDirection, NotificationEventInit, NotificationOptions, NotificationPermission, ObservableInspector, OrientationSensorOptions, PaymentComplete, PaymentCompleteDetails, PaymentDetailsInit, PaymentMethodChangeEventInit, PaymentMethodData, PaymentOptions, PaymentRequestUpdateEventInit, PaymentShippingType, PaymentValidationErrors } from "./part-049.ts";
import type { PerformanceObserverInit, PeriodicSyncEventInit, PermissionState, PictureInPictureEventInit, PointerEventInit } from "./part-050.ts";
import type { SecurePaymentConfirmationAvailability } from "./part-052.ts";
import type { SubscribeOptions, SubscriptionObserver } from "./part-053.ts";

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

export interface Subscriber {
	next(value: unknown): void;
	error(error: unknown): void;
	complete(): void;
	addTeardown(teardown: Function): void;
	readonly active: boolean;
	readonly signal: AbortSignal;
}

export interface SubscriberConstructor extends Function {
	readonly prototype: Subscriber;
}

export interface Observable {
	subscribe(observer?: Function | SubscriptionObserver, options?: SubscribeOptions): void;
	takeUntil(value: unknown): Observable;
	map(mapper: Function): Observable;
	filter(predicate: Function): Observable;
	take(amount: number): Observable;
	drop(amount: number): Observable;
	flatMap(mapper: Function): Observable;
	switchMap(mapper: Function): Observable;
	inspect(inspectorUnion?: Function | ObservableInspector): Observable;
	catch(callback: Function): Observable;
	finally(callback: Function): Observable;
	toArray(options?: SubscribeOptions): Promise<Iterable<unknown>>;
	forEach(callback: Function, options?: SubscribeOptions): Promise<void>;
	every(predicate: Function, options?: SubscribeOptions): Promise<boolean>;
	first(options?: SubscribeOptions): Promise<unknown>;
	last(options?: SubscribeOptions): Promise<unknown>;
	find(predicate: Function, options?: SubscribeOptions): Promise<unknown>;
	some(predicate: Function, options?: SubscribeOptions): Promise<boolean>;
	reduce(reducer: Function, initialValue?: unknown, options?: SubscribeOptions): Promise<unknown>;
}

export interface ObservableConstructor extends Function {
	new (callback: Function): Observable;
	readonly prototype: Observable;
	from(value: unknown): Observable;
}

export interface DeviceOrientationEvent extends Event {
	readonly alpha: number | null;
	readonly beta: number | null;
	readonly gamma: number | null;
	readonly absolute?: boolean;
}

export interface DeviceOrientationEventConstructor extends Function {
	new (type: string, eventInitDict?: DeviceOrientationEventInit): DeviceOrientationEvent;
	readonly prototype: DeviceOrientationEvent;
	requestPermission?(absolute?: boolean): Promise<PermissionState>;
}

export interface DeviceMotionEventAcceleration {
	readonly x: number | null;
	readonly y: number | null;
	readonly z: number | null;
}

export interface DeviceMotionEventAccelerationConstructor extends Function {
	readonly prototype: DeviceMotionEventAcceleration;
}

export interface DeviceMotionEventRotationRate {
	readonly alpha: number | null;
	readonly beta: number | null;
	readonly gamma: number | null;
}

export interface DeviceMotionEventRotationRateConstructor extends Function {
	readonly prototype: DeviceMotionEventRotationRate;
}

export interface DeviceMotionEvent extends Event {
	readonly acceleration: unknown;
	readonly accelerationIncludingGravity: unknown;
	readonly rotationRate: unknown;
	readonly interval: number;
}

export interface DeviceMotionEventConstructor extends Function {
	new (type: string, eventInitDict?: DeviceMotionEventInit): DeviceMotionEvent;
	readonly prototype: DeviceMotionEvent;
	requestPermission?(): Promise<PermissionState>;
}

export interface OrientationSensor extends Sensor {
	readonly quaternion: Iterable<number> | null;
	populateMatrix(targetMatrix: unknown | unknown | DOMMatrix): void;
}

export interface OrientationSensorConstructor extends Function {
	readonly prototype: OrientationSensor;
}

export interface AbsoluteOrientationSensor extends OrientationSensor {

}

export interface AbsoluteOrientationSensorConstructor extends Function {
	new (sensorOptions?: OrientationSensorOptions): AbsoluteOrientationSensor;
	readonly prototype: AbsoluteOrientationSensor;
}

export interface RelativeOrientationSensor extends OrientationSensor {

}

export interface RelativeOrientationSensorConstructor extends Function {
	new (sensorOptions?: OrientationSensorOptions): RelativeOrientationSensor;
	readonly prototype: RelativeOrientationSensor;
}

export interface PerformancePaintTiming extends PerformanceEntry {
	toJSON(): unknown;
	readonly paintTime?: number;
	readonly presentationTime?: number | null;
}

export interface PerformancePaintTimingConstructor extends Function {
	readonly prototype: PerformancePaintTiming;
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

export interface PermissionsPolicy {
	allowsFeature(feature: string, origin?: string): boolean;
	features(): Iterable<string>;
	allowedFeatures(): Iterable<string>;
	getAllowlistForFeature(feature: string): Iterable<string>;
}

export interface PermissionsPolicyConstructor extends Function {
	readonly prototype: PermissionsPolicy;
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

export interface PointerEvent extends MouseEvent {
	readonly pointerId: number;
	readonly width: number;
	readonly height: number;
	readonly pressure: number;
	readonly tangentialPressure: number;
	readonly tiltX: number;
	readonly tiltY: number;
	readonly twist: number;
	readonly altitudeAngle?: number;
	readonly azimuthAngle?: number;
	readonly pointerType: string;
	readonly isPrimary: boolean;
	readonly persistentDeviceId?: number;
	getCoalescedEvents?(): Iterable<PointerEvent>;
	getPredictedEvents?(): Iterable<PointerEvent>;
}

export interface PointerEventConstructor extends Function {
	new (type: string, eventInitDict?: PointerEventInit): PointerEvent;
	readonly prototype: PointerEvent;
}

