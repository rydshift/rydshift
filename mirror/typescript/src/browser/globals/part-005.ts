// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { USBInTransferResult, USBIsochronousInTransferResult, USBOutTransferResult } from "./part-004.ts";
import type { EventCounts } from "./part-007.ts";
import type { CSSRule, CSSRuleList, CSSStyleDeclaration } from "./part-008.ts";
import type { PerformanceNavigation, PerformanceTiming, XRAnchor } from "./part-012.ts";
import type { PerformanceEntry } from "./part-013.ts";
import type { Blob } from "./part-016.ts";
import type { CSSAnimation, XRInputSource, XRPose, XRRigidTransform, XRSpace } from "./part-017.ts";
import type { Event, EventTarget } from "./part-021.ts";
import type { DOMPointReadOnly, DOMRect } from "./part-024.ts";
import type { DataTransfer } from "./part-032.ts";
import type { PerformanceMark, PerformanceMeasure } from "./part-037.ts";
import type { AccelerometerSensorOptions, Sensor } from "./part-039.ts";
import type { AnimationEventInit } from "./part-040.ts";
import type { ClipboardChangeEventInit, ClipboardEventInit } from "./part-041.ts";
import type { DOMPointInit } from "./part-042.ts";
import type { MemoryMeasurement } from "./part-048.ts";
import type { PerformanceMarkOptions, PerformanceMeasureOptions } from "./part-049.ts";
import type { PresentationStyle, QuotaExceededErrorOptions } from "./part-050.ts";
import type { TrustedTypePolicyOptions, USBControlTransferParameters, USBDirection, USBEndpointType, USBTransferStatus } from "./part-054.ts";
import type { XRRayDirectionInit } from "./part-055.ts";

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

export interface TrustedHTML {
	toJSON?(): string;
}

export interface TrustedHTMLConstructor extends Function {
	readonly prototype: TrustedHTML;
}

export interface TrustedScript {
	toJSON?(): string;
}

export interface TrustedScriptConstructor extends Function {
	readonly prototype: TrustedScript;
}

export interface TrustedScriptURL {
	toJSON?(): string;
}

export interface TrustedScriptURLConstructor extends Function {
	readonly prototype: TrustedScriptURL;
}

export interface TrustedTypePolicyFactory {
	createPolicy(policyName: string, policyOptions?: TrustedTypePolicyOptions): TrustedTypePolicy;
	isHTML(value: unknown): boolean;
	isScript(value: unknown): boolean;
	isScriptURL(value: unknown): boolean;
	readonly emptyHTML: TrustedHTML;
	readonly emptyScript: TrustedScript;
	getAttributeType(tagName: string, attribute: string, elementNs?: string | null, attrNs?: string | null): string | null;
	getPropertyType(tagName: string, property: string, elementNs?: string | null): string | null;
	readonly defaultPolicy: TrustedTypePolicy | null;
}

export interface TrustedTypePolicyFactoryConstructor extends Function {
	readonly prototype: TrustedTypePolicyFactory;
}

export interface TrustedTypePolicy {
	readonly name: string;
	createHTML(input: string, ...arguments_: unknown[]): TrustedHTML;
	createScript(input: string, ...arguments_: unknown[]): TrustedScript;
	createScriptURL(input: string, ...arguments_: unknown[]): TrustedScriptURL;
}

export interface TrustedTypePolicyConstructor extends Function {
	readonly prototype: TrustedTypePolicy;
}

export interface AnimationEvent extends Event {
	readonly animationName: string;
	readonly elapsedTime: number;
	readonly pseudoElement: string;
	readonly animation?: CSSAnimation | null;
}

export interface AnimationEventConstructor extends Function {
	new (type: string, animationEventInitDict?: AnimationEventInit): AnimationEvent;
	readonly prototype: AnimationEvent;
}

export interface CSSKeyframeRule extends CSSRule {
	keyText: string;
	readonly style: CSSStyleDeclaration;
}

export interface CSSKeyframeRuleConstructor extends Function {
	readonly prototype: CSSKeyframeRule;
}

export interface CSSKeyframesRule extends CSSRule {
	name: string;
	readonly cssRules: CSSRuleList;
	readonly length: number;
	appendRule(rule: string): void;
	deleteRule(select: string): void;
	findRule(select: string): CSSKeyframeRule | null;
}

export interface CSSKeyframesRuleConstructor extends Function {
	readonly prototype: CSSKeyframesRule;
}

export interface QuotaExceededError extends DOMException {
	readonly quota: number | null;
	readonly requested: number | null;
}

export interface QuotaExceededErrorConstructor extends Function {
	new (message?: string, options?: QuotaExceededErrorOptions): QuotaExceededError;
	readonly prototype: QuotaExceededError;
}

export interface DOMException {
	readonly name: string;
	readonly message: string;
	readonly code: number;
}

export interface DOMExceptionConstructor extends Function {
	new (message?: string, name?: string): DOMException;
	readonly prototype: DOMException;
}

export interface WEBGL_depth_texture {

}

export interface WEBGL_depth_textureConstructor extends Function {
	readonly prototype: WEBGL_depth_texture;
}

export interface Viewport {
	readonly segments: Iterable<DOMRect> | null;
}

export interface ViewportConstructor extends Function {
	readonly prototype: Viewport;
}

export interface Performance extends EventTarget {
	now(): number;
	readonly timeOrigin: number;
	toJSON(): unknown;
	measureUserAgentSpecificMemory?(): Promise<MemoryMeasurement>;
	readonly eventCounts?: EventCounts;
	readonly interactionCount?: number;
	readonly timing: PerformanceTiming;
	readonly navigation?: PerformanceNavigation;
	getEntries(): Iterable<PerformanceEntry>;
	getEntriesByType(type: string): Iterable<PerformanceEntry>;
	getEntriesByName(name: string, type?: string): Iterable<PerformanceEntry>;
	clearResourceTimings(): void;
	setResourceTimingBufferSize(maxSize: number): void;
	onresourcetimingbufferfull: unknown;
	mark(markName: string, markOptions?: PerformanceMarkOptions): PerformanceMark;
	clearMarks(markName?: string): void;
	measure(measureName: string, startOrMeasureOptions?: string | PerformanceMeasureOptions, endMark?: string): PerformanceMeasure;
	clearMeasures(measureName?: string): void;
}

export interface PerformanceConstructor extends Function {
	readonly prototype: Performance;
}

export interface Accelerometer extends Sensor {
	readonly x: number | null;
	readonly y: number | null;
	readonly z: number | null;
}

export interface AccelerometerConstructor extends Function {
	new (options?: AccelerometerSensorOptions): Accelerometer;
	readonly prototype: Accelerometer;
}

export interface LinearAccelerationSensor extends Accelerometer {

}

export interface LinearAccelerationSensorConstructor extends Function {
	new (options?: AccelerometerSensorOptions): LinearAccelerationSensor;
	readonly prototype: LinearAccelerationSensor;
}

export interface GravitySensor extends Accelerometer {

}

export interface GravitySensorConstructor extends Function {
	new (options?: AccelerometerSensorOptions): GravitySensor;
	readonly prototype: GravitySensor;
}

export interface XRHitTestSource {
	cancel(): void;
}

export interface XRHitTestSourceConstructor extends Function {
	readonly prototype: XRHitTestSource;
}

export interface XRTransientInputHitTestSource {
	cancel(): void;
}

export interface XRTransientInputHitTestSourceConstructor extends Function {
	readonly prototype: XRTransientInputHitTestSource;
}

export interface XRHitTestResult {
	getPose(baseSpace: XRSpace): XRPose | null;
	createAnchor?(): Promise<XRAnchor>;
}

export interface XRHitTestResultConstructor extends Function {
	readonly prototype: XRHitTestResult;
}

export interface XRTransientInputHitTestResult {
	readonly inputSource: XRInputSource;
	readonly results: Iterable<XRHitTestResult>;
}

export interface XRTransientInputHitTestResultConstructor extends Function {
	readonly prototype: XRTransientInputHitTestResult;
}

export interface XRRay {
	readonly origin: DOMPointReadOnly;
	readonly direction: DOMPointReadOnly;
	readonly matrix: unknown;
}

export interface XRRayConstructor extends Function {
	new (origin?: DOMPointInit, direction?: XRRayDirectionInit): XRRay;
	new (transform: XRRigidTransform): XRRay;
	readonly prototype: XRRay;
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

