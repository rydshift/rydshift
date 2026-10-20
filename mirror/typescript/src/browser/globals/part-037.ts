// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { XRCamera } from "./part-007.ts";
import type { XRWebGLDepthInformation } from "./part-009.ts";
import type { PerformanceEntry, ScreenOrientation } from "./part-013.ts";
import type { XRLightProbe } from "./part-014.ts";
import type { WebGL2RenderingContext } from "./part-016.ts";
import type { XRFrame, XRLayer, XRRigidTransform, XRSession, XRSpace, XRView, XRViewport } from "./part-017.ts";
import type { WebGLObject, WebGLRenderingContext, WebGLTexture } from "./part-020.ts";
import type { Event, EventTarget, Node } from "./part-021.ts";
import type { DOMPointReadOnly } from "./part-024.ts";
import type { MessagePort } from "./part-034.ts";
import type { BaseAudioContext } from "./part-035.ts";
import type { AudioNode, AudioParam } from "./part-036.ts";
import type { AudioWorkletNodeOptions } from "./part-040.ts";
import type { LoginStatus, MediaQueryListEventInit } from "./part-047.ts";
import type { NavigatorUABrandVersion } from "./part-048.ts";
import type { PerformanceMarkOptions } from "./part-049.ts";
import type { PositionOptions } from "./part-050.ts";
import type { UADataValues, UALowEntropyJSON } from "./part-054.ts";
import type { XRCubeLayerInit, XRCylinderLayerInit, XREquirectLayerInit, XREye, XRLayerEventInit, XRLayerLayout, XRProjectionLayerInit, XRQuadLayerInit } from "./part-055.ts";

export interface AudioParamMap {
	readonly size: number;
	get(key: string): AudioParam | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, AudioParam]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<AudioParam>;
}

export interface AudioParamMapConstructor extends Function {
	readonly prototype: AudioParamMap;
}

export interface AudioWorkletNode extends AudioNode {
	readonly parameters: AudioParamMap;
	readonly port: MessagePort;
	onprocessorerror: unknown;
}

export interface AudioWorkletNodeConstructor extends Function {
	new (context: BaseAudioContext, name: string, options?: AudioWorkletNodeOptions): AudioWorkletNode;
	readonly prototype: AudioWorkletNode;
}

export interface AudioPlaybackStats {
	readonly underrunDuration: number;
	readonly underrunEvents: number;
	readonly totalDuration: number;
	readonly averageLatency: number;
	readonly minimumLatency: number;
	readonly maximumLatency: number;
	resetLatency(): void;
	toJSON(): unknown;
}

export interface AudioPlaybackStatsConstructor extends Function {
	readonly prototype: AudioPlaybackStats;
}

export interface PerformanceLongTaskTiming extends PerformanceEntry {
	readonly startTime: number;
	readonly duration: number;
	readonly name: string;
	readonly entryType: string;
	readonly attribution: Iterable<TaskAttributionTiming>;
	toJSON(): unknown;
}

export interface PerformanceLongTaskTimingConstructor extends Function {
	readonly prototype: PerformanceLongTaskTiming;
}

export interface TaskAttributionTiming extends PerformanceEntry {
	readonly startTime: number;
	readonly duration: number;
	readonly name: string;
	readonly entryType: string;
	readonly containerType: string;
	readonly containerSrc: string;
	readonly containerId: string;
	readonly containerName: string;
	toJSON(): unknown;
}

export interface TaskAttributionTimingConstructor extends Function {
	readonly prototype: TaskAttributionTiming;
}

export interface WebGLVertexArrayObjectOES extends WebGLObject {

}

export interface WebGLVertexArrayObjectOESConstructor extends Function {
	readonly prototype: WebGLVertexArrayObjectOES;
}

export interface OES_vertex_array_object {
	createVertexArrayOES(): WebGLVertexArrayObjectOES;
	deleteVertexArrayOES(arrayObject: WebGLVertexArrayObjectOES | null): void;
	isVertexArrayOES(arrayObject: WebGLVertexArrayObjectOES | null): boolean;
	bindVertexArrayOES(arrayObject: WebGLVertexArrayObjectOES | null): void;
}

export interface OES_vertex_array_objectConstructor extends Function {
	readonly prototype: OES_vertex_array_object;
}

export interface XRCompositionLayer extends XRLayer {
	readonly layout: XRLayerLayout;
	blendTextureSourceAlpha: boolean;
	forceMonoPresentation: boolean;
	opacity: number;
	readonly mipLevels: number;
	readonly needsRedraw: boolean;
	destroy(): void;
}

export interface XRCompositionLayerConstructor extends Function {
	readonly prototype: XRCompositionLayer;
}

export interface XRProjectionLayer extends XRCompositionLayer {
	readonly textureWidth: number;
	readonly textureHeight: number;
	readonly textureArrayLength: number;
	readonly ignoreDepthValues: boolean;
	fixedFoveation: number | null;
	deltaPose: XRRigidTransform | null;
}

export interface XRProjectionLayerConstructor extends Function {
	readonly prototype: XRProjectionLayer;
}

export interface XRQuadLayer extends XRCompositionLayer {
	space: XRSpace;
	transform: XRRigidTransform;
	width: number;
	height: number;
	onredraw: unknown;
}

export interface XRQuadLayerConstructor extends Function {
	readonly prototype: XRQuadLayer;
}

export interface XRCylinderLayer extends XRCompositionLayer {
	space: XRSpace;
	transform: XRRigidTransform;
	radius: number;
	centralAngle: number;
	aspectRatio: number;
	onredraw: unknown;
}

export interface XRCylinderLayerConstructor extends Function {
	readonly prototype: XRCylinderLayer;
}

export interface XREquirectLayer extends XRCompositionLayer {
	space: XRSpace;
	transform: XRRigidTransform;
	radius: number;
	centralHorizontalAngle: number;
	upperVerticalAngle: number;
	lowerVerticalAngle: number;
	onredraw: unknown;
}

export interface XREquirectLayerConstructor extends Function {
	readonly prototype: XREquirectLayer;
}

export interface XRCubeLayer extends XRCompositionLayer {
	space: XRSpace;
	orientation: DOMPointReadOnly;
	onredraw: unknown;
}

export interface XRCubeLayerConstructor extends Function {
	readonly prototype: XRCubeLayer;
}

export interface XRSubImage {
	readonly viewport: XRViewport;
}

export interface XRSubImageConstructor extends Function {
	readonly prototype: XRSubImage;
}

export interface XRWebGLSubImage extends XRSubImage {
	readonly colorTexture: WebGLTexture;
	readonly depthStencilTexture: WebGLTexture | null;
	readonly motionVectorTexture: WebGLTexture | null;
	readonly imageIndex: number | null;
	readonly colorTextureWidth: number;
	readonly colorTextureHeight: number;
	readonly depthStencilTextureWidth: number | null;
	readonly depthStencilTextureHeight: number | null;
}

export interface XRWebGLSubImageConstructor extends Function {
	readonly prototype: XRWebGLSubImage;
}

export interface XRWebGLBinding {
	readonly nativeProjectionScaleFactor?: number;
	readonly usesDepthValues?: boolean;
	createProjectionLayer?(init?: XRProjectionLayerInit): XRProjectionLayer;
	createQuadLayer?(init?: XRQuadLayerInit): XRQuadLayer;
	createCylinderLayer?(init?: XRCylinderLayerInit): XRCylinderLayer;
	createEquirectLayer?(init?: XREquirectLayerInit): XREquirectLayer;
	createCubeLayer?(init?: XRCubeLayerInit): XRCubeLayer;
	getSubImage?(layer: XRCompositionLayer, frame: XRFrame, eye?: XREye): XRWebGLSubImage;
	getViewSubImage?(layer: XRProjectionLayer, view: XRView): XRWebGLSubImage;
	getCameraImage?(camera: XRCamera): WebGLTexture | null;
	getDepthInformation?(view: XRView): XRWebGLDepthInformation | null;
	getReflectionCubeMap?(lightProbe: XRLightProbe): WebGLTexture | null;
}

export interface XRWebGLBindingConstructor extends Function {
	new (session: XRSession, context: WebGLRenderingContext | WebGL2RenderingContext): XRWebGLBinding;
	readonly prototype: XRWebGLBinding;
}

export interface XRLayerEvent extends Event {
	readonly layer: XRLayer;
}

export interface XRLayerEventConstructor extends Function {
	new (type: string, eventInitDict: XRLayerEventInit): XRLayerEvent;
	readonly prototype: XRLayerEvent;
}

export interface NavigatorUAData {
	readonly brands: Iterable<NavigatorUABrandVersion>;
	readonly mobile: boolean;
	readonly platform?: string;
	getHighEntropyValues(hints: Iterable<string>): Promise<UADataValues>;
	toJSON?(): UALowEntropyJSON;
}

export interface NavigatorUADataConstructor extends Function {
	readonly prototype: NavigatorUAData;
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

export interface WEBGL_compressed_texture_astc {
	getSupportedProfiles(): Iterable<string>;
}

export interface WEBGL_compressed_texture_astcConstructor extends Function {
	readonly prototype: WEBGL_compressed_texture_astc;
}

export interface SnapEvent extends Event {
	readonly snapTargetBlock: Node | null;
	readonly snapTargetInline: Node | null;
}

export interface SnapEventConstructor extends Function {
	readonly prototype: SnapEvent;
}

export interface Geolocation {
	getCurrentPosition(successCallback: Function, errorCallback?: Function | null, options?: PositionOptions): void;
	watchPosition(successCallback: Function, errorCallback?: Function | null, options?: PositionOptions): number;
	clearWatch(watchId: number): void;
}

export interface GeolocationConstructor extends Function {
	readonly prototype: Geolocation;
}

export interface GeolocationPosition {
	readonly coords: GeolocationCoordinates;
	readonly timestamp: number;
	toJSON?(): unknown;
}

export interface GeolocationPositionConstructor extends Function {
	readonly prototype: GeolocationPosition;
}

export interface GeolocationCoordinates {
	readonly accuracy: number;
	readonly latitude: number;
	readonly longitude: number;
	readonly altitude: number | null;
	readonly altitudeAccuracy: number | null;
	readonly heading: number | null;
	readonly speed: number | null;
	toJSON?(): unknown;
}

export interface GeolocationCoordinatesConstructor extends Function {
	readonly prototype: GeolocationCoordinates;
}

export interface GeolocationPositionError {
	readonly code: number;
	readonly message: string;
}

export interface GeolocationPositionErrorConstructor extends Function {
	readonly prototype: GeolocationPositionError;
}

export interface NavigatorLogin {
	setStatus(status: LoginStatus): Promise<void>;
}

export interface NavigatorLoginConstructor extends Function {
	readonly prototype: NavigatorLogin;
}

export interface OES_element_index_uint {

}

export interface OES_element_index_uintConstructor extends Function {
	readonly prototype: OES_element_index_uint;
}

export interface MediaQueryList extends EventTarget {
	readonly media: string;
	readonly matches: boolean;
	addListener(callback: Function | { handleEvent(...args: never[]): unknown } | null): void;
	removeListener(callback: Function | { handleEvent(...args: never[]): unknown } | null): void;
	onchange: unknown;
}

export interface MediaQueryListConstructor extends Function {
	readonly prototype: MediaQueryList;
}

export interface MediaQueryListEvent extends Event {
	readonly media: string;
	readonly matches: boolean;
}

export interface MediaQueryListEventConstructor extends Function {
	new (type: string, eventInitDict?: MediaQueryListEventInit): MediaQueryListEvent;
	readonly prototype: MediaQueryListEvent;
}

export interface Screen {
	readonly availWidth: number;
	readonly availHeight: number;
	readonly width: number;
	readonly height: number;
	readonly colorDepth: number;
	readonly pixelDepth: number;
	readonly isExtended?: boolean;
	onchange?: unknown;
	readonly orientation: ScreenOrientation;
}

export interface ScreenConstructor extends Function {
	readonly prototype: Screen;
}

