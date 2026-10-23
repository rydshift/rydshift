// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { SVGAngle, SVGAnimatedAngle, SVGAnimatedEnumeration, SVGAnimatedLength, SVGAnimatedNumber, SVGAnimatedRect, SVGAnimatedString, SVGElement, SVGGraphicsElement } from "./part-001.ts";
import type { SVGAnimatedPreserveAspectRatio, SVGAnimatedTransformList } from "./part-002.ts";
import type { EventTarget } from "./part-008.ts";
import type { DOMTokenList } from "./part-010.ts";
import type { Request, Response } from "./part-012.ts";
import type { Sensor } from "./part-013.ts";
import type { ExtendableEvent } from "./part-027.ts";
import type { URL } from "./part-029.ts";
import type { WebGLShader } from "./part-033.ts";
import type { XRSpace } from "./part-037.ts";
import type { AccelerometerSensorOptions } from "./part-039.ts";
import type { AudioSessionType, BackgroundFetchEventInit, BackgroundFetchFailureReason, BackgroundFetchOptions } from "./part-040.ts";
import type { BackgroundFetchResult, BackgroundFetchUIOptions, CacheQueryOptions } from "./part-041.ts";

export interface SVGForeignObjectElement extends SVGGraphicsElement {
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
}

export interface SVGForeignObjectElementConstructor extends Function {
	readonly prototype: SVGForeignObjectElement;
}

export interface SVGMarkerElement extends SVGElement {
	readonly refX: SVGAnimatedLength;
	readonly refY: SVGAnimatedLength;
	readonly markerUnits: SVGAnimatedEnumeration;
	readonly markerWidth: SVGAnimatedLength;
	readonly markerHeight: SVGAnimatedLength;
	readonly orientType: SVGAnimatedEnumeration;
	readonly orientAngle: SVGAnimatedAngle;
	orient?: string;
	setOrientToAuto(): void;
	setOrientToAngle(angle: SVGAngle): void;
	readonly viewBox: SVGAnimatedRect;
	readonly preserveAspectRatio: SVGAnimatedPreserveAspectRatio;
}

export interface SVGMarkerElementConstructor extends Function {
	readonly prototype: SVGMarkerElement;
}

export interface SVGGradientElement extends SVGElement {
	readonly gradientUnits: SVGAnimatedEnumeration;
	readonly gradientTransform: SVGAnimatedTransformList;
	readonly spreadMethod: SVGAnimatedEnumeration;
	readonly href: SVGAnimatedString;
}

export interface SVGGradientElementConstructor extends Function {
	readonly prototype: SVGGradientElement;
}

export interface SVGLinearGradientElement extends SVGGradientElement {
	readonly x1: SVGAnimatedLength;
	readonly y1: SVGAnimatedLength;
	readonly x2: SVGAnimatedLength;
	readonly y2: SVGAnimatedLength;
}

export interface SVGLinearGradientElementConstructor extends Function {
	readonly prototype: SVGLinearGradientElement;
}

export interface SVGRadialGradientElement extends SVGGradientElement {
	readonly cx: SVGAnimatedLength;
	readonly cy: SVGAnimatedLength;
	readonly r: SVGAnimatedLength;
	readonly fx: SVGAnimatedLength;
	readonly fy: SVGAnimatedLength;
	readonly fr: SVGAnimatedLength;
}

export interface SVGRadialGradientElementConstructor extends Function {
	readonly prototype: SVGRadialGradientElement;
}

export interface SVGStopElement extends SVGElement {
	readonly offset: SVGAnimatedNumber;
}

export interface SVGStopElementConstructor extends Function {
	readonly prototype: SVGStopElement;
}

export interface SVGPatternElement extends SVGElement {
	readonly patternUnits: SVGAnimatedEnumeration;
	readonly patternContentUnits: SVGAnimatedEnumeration;
	readonly patternTransform: SVGAnimatedTransformList;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly viewBox: SVGAnimatedRect;
	readonly preserveAspectRatio: SVGAnimatedPreserveAspectRatio;
	readonly href: SVGAnimatedString;
}

export interface SVGPatternElementConstructor extends Function {
	readonly prototype: SVGPatternElement;
}

export interface SVGScriptElement extends SVGElement {
	type: string;
	crossOrigin?: string | null;
	readonly href: SVGAnimatedString;
}

export interface SVGScriptElementConstructor extends Function {
	readonly prototype: SVGScriptElement;
}

export interface SVGAElement extends SVGGraphicsElement {
	readonly target: SVGAnimatedString;
	download?: string;
	ping?: string;
	rel?: string;
	readonly relList?: DOMTokenList;
	referrerPolicy?: string;
	readonly href: SVGAnimatedString;
	readonly origin?: string;
	protocol?: string;
	username?: string;
	password?: string;
	host?: string;
	hostname?: string;
	port?: string;
	pathname?: string;
	search?: string;
	hash?: string;
	hreflang?: string;
	type?: string;
}

export interface SVGAElementConstructor extends Function {
	readonly prototype: SVGAElement;
}

export interface SVGViewElement extends SVGElement {
	readonly viewBox: SVGAnimatedRect;
	readonly preserveAspectRatio: SVGAnimatedPreserveAspectRatio;
}

export interface SVGViewElementConstructor extends Function {
	readonly prototype: SVGViewElement;
}

export interface WEBGL_color_buffer_float {

}

export interface WEBGL_color_buffer_floatConstructor extends Function {
	readonly prototype: WEBGL_color_buffer_float;
}

export interface WEBGL_compressed_texture_astc {
	getSupportedProfiles(): Iterable<string>;
}

export interface WEBGL_compressed_texture_astcConstructor extends Function {
	readonly prototype: WEBGL_compressed_texture_astc;
}

export interface WEBGL_compressed_texture_etc {

}

export interface WEBGL_compressed_texture_etcConstructor extends Function {
	readonly prototype: WEBGL_compressed_texture_etc;
}

export interface WEBGL_compressed_texture_etc1 {

}

export interface WEBGL_compressed_texture_etc1Constructor extends Function {
	readonly prototype: WEBGL_compressed_texture_etc1;
}

export interface WEBGL_compressed_texture_pvrtc {

}

export interface WEBGL_compressed_texture_pvrtcConstructor extends Function {
	readonly prototype: WEBGL_compressed_texture_pvrtc;
}

export interface WEBGL_compressed_texture_s3tc {

}

export interface WEBGL_compressed_texture_s3tcConstructor extends Function {
	readonly prototype: WEBGL_compressed_texture_s3tc;
}

export interface WEBGL_compressed_texture_s3tc_srgb {

}

export interface WEBGL_compressed_texture_s3tc_srgbConstructor extends Function {
	readonly prototype: WEBGL_compressed_texture_s3tc_srgb;
}

export interface WEBGL_debug_renderer_info {

}

export interface WEBGL_debug_renderer_infoConstructor extends Function {
	readonly prototype: WEBGL_debug_renderer_info;
}

export interface WEBGL_debug_shaders {
	getTranslatedShaderSource(shader: WebGLShader): string;
}

export interface WEBGL_debug_shadersConstructor extends Function {
	readonly prototype: WEBGL_debug_shaders;
}

export interface WEBGL_depth_texture {

}

export interface WEBGL_depth_textureConstructor extends Function {
	readonly prototype: WEBGL_depth_texture;
}

export interface WEBGL_draw_buffers {
	drawBuffersWEBGL(buffers: Iterable<number>): void;
}

export interface WEBGL_draw_buffersConstructor extends Function {
	readonly prototype: WEBGL_draw_buffers;
}

export interface WEBGL_lose_context {
	loseContext(): void;
	restoreContext(): void;
}

export interface WEBGL_lose_contextConstructor extends Function {
	readonly prototype: WEBGL_lose_context;
}

export interface WEBGL_multi_draw {
	multiDrawArraysWEBGL(mode: number, firstsList: unknown | Iterable<number>, firstsOffset: number, countsList: unknown | Iterable<number>, countsOffset: number, drawcount: number): void;
	multiDrawElementsWEBGL(mode: number, countsList: unknown | Iterable<number>, countsOffset: number, type: number, offsetsList: unknown | Iterable<number>, offsetsOffset: number, drawcount: number): void;
	multiDrawArraysInstancedWEBGL(mode: number, firstsList: unknown | Iterable<number>, firstsOffset: number, countsList: unknown | Iterable<number>, countsOffset: number, instanceCountsList: unknown | Iterable<number>, instanceCountsOffset: number, drawcount: number): void;
	multiDrawElementsInstancedWEBGL(mode: number, countsList: unknown | Iterable<number>, countsOffset: number, type: number, offsetsList: unknown | Iterable<number>, offsetsOffset: number, instanceCountsList: unknown | Iterable<number>, instanceCountsOffset: number, drawcount: number): void;
}

export interface WEBGL_multi_drawConstructor extends Function {
	readonly prototype: WEBGL_multi_draw;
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

export interface XRAnchor {
	readonly anchorSpace: XRSpace;
	delete(): void;
}

export interface XRAnchorConstructor extends Function {
	readonly prototype: XRAnchor;
}

export interface XRAnchorSet {
	readonly size: number;
	has(value: XRAnchor): boolean;
	values(): IterableIterator<XRAnchor>;
}

export interface XRAnchorSetConstructor extends Function {
	readonly prototype: XRAnchorSet;
}

export interface AnimationTrigger {

}

export interface AnimationTriggerConstructor extends Function {
	readonly prototype: AnimationTrigger;
}

export interface AudioSession extends EventTarget {
	type: AudioSessionType;
}

export interface AudioSessionConstructor extends Function {
	readonly prototype: AudioSession;
}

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

