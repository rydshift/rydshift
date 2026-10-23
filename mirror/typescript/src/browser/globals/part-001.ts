// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { IDBDatabase, IDBObjectStore } from "./part-000.ts";
import type { SVGAnimatedTransformList, SVGSVGElement } from "./part-002.ts";
import type { StylePropertyMap } from "./part-006.ts";
import type { CSSStyleDeclaration } from "./part-007.ts";
import type { EventTarget } from "./part-008.ts";
import type { Element } from "./part-010.ts";
import type { DOMStringList, DOMStringMap } from "./part-014.ts";
import type { TrustedScriptURL } from "./part-029.ts";
import type { WebGLObject, WebGLTexture } from "./part-033.ts";
import type { DOMException } from "./part-035.ts";
import type { DOMPointInit } from "./part-042.ts";
import type { FocusOptions } from "./part-043.ts";
import type { IDBTransactionDurability, IDBTransactionMode } from "./part-045.ts";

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

export interface KHR_parallel_shader_compile {

}

export interface KHR_parallel_shader_compileConstructor extends Function {
	readonly prototype: KHR_parallel_shader_compile;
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

export interface OES_element_index_uint {

}

export interface OES_element_index_uintConstructor extends Function {
	readonly prototype: OES_element_index_uint;
}

export interface OES_fbo_render_mipmap {

}

export interface OES_fbo_render_mipmapConstructor extends Function {
	readonly prototype: OES_fbo_render_mipmap;
}

export interface OES_standard_derivatives {

}

export interface OES_standard_derivativesConstructor extends Function {
	readonly prototype: OES_standard_derivatives;
}

export interface OES_texture_float {

}

export interface OES_texture_floatConstructor extends Function {
	readonly prototype: OES_texture_float;
}

export interface OES_texture_float_linear {

}

export interface OES_texture_float_linearConstructor extends Function {
	readonly prototype: OES_texture_float_linear;
}

export interface OES_texture_half_float {

}

export interface OES_texture_half_floatConstructor extends Function {
	readonly prototype: OES_texture_half_float;
}

export interface OES_texture_half_float_linear {

}

export interface OES_texture_half_float_linearConstructor extends Function {
	readonly prototype: OES_texture_half_float_linear;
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

export interface OVR_multiview2 {
	framebufferTextureMultiviewOVR(target: number, attachment: number, texture: WebGLTexture | null, level: number, baseViewIndex: number, numViews: number): void;
}

export interface OVR_multiview2Constructor extends Function {
	readonly prototype: OVR_multiview2;
}

export interface SVGElement extends Omit<Element, "className"> {
	readonly className: SVGAnimatedString;
	readonly ownerSVGElement: SVGSVGElement | null;
	readonly viewportElement: SVGElement | null;
	onanimationstart: unknown;
	onanimationiteration: unknown;
	onanimationend: unknown;
	onanimationcancel?: unknown;
	ontransitionrun: unknown;
	ontransitionstart: unknown;
	ontransitionend: unknown;
	ontransitioncancel: unknown;
	onauxclick?: unknown;
	onbeforeinput: unknown;
	onbeforematch?: unknown;
	onblur: unknown;
	onclick: unknown;
	oncontextmenu?: unknown;
	oncopy: unknown;
	oncut: unknown;
	ondblclick: unknown;
	onerror: unknown;
	onfocus: unknown;
	oninput: unknown;
	onkeydown: unknown;
	onkeypress?: unknown;
	onkeyup: unknown;
	onload: unknown;
	onmousedown: unknown;
	onmouseenter: unknown;
	onmouseleave: unknown;
	onmousemove: unknown;
	onmouseout: unknown;
	onmouseover: unknown;
	onmouseup: unknown;
	onpaste: unknown;
	onscroll: unknown;
	onscrollend?: unknown;
	onsecuritypolicyviolation: unknown;
	onwheel?: unknown;
	onpointerover: unknown;
	onpointerenter: unknown;
	onpointerdown: unknown;
	onpointermove: unknown;
	onpointerrawupdate?: unknown;
	onpointerup: unknown;
	onpointercancel: unknown;
	onpointerout: unknown;
	onpointerleave: unknown;
	ongotpointercapture: unknown;
	onlostpointercapture: unknown;
	onselectstart?: unknown;
	ontouchstart?: unknown;
	ontouchend?: unknown;
	ontouchmove?: unknown;
	ontouchcancel?: unknown;
	onbeforexrselect?: unknown;
	readonly dataset: DOMStringMap;
	nonce: string;
	autofocus: boolean;
	tabIndex: number;
	focus(options?: FocusOptions): void;
	blur(): void;
	readonly attributeStyleMap?: StylePropertyMap;
	readonly style: CSSStyleDeclaration;
}

export interface SVGElementConstructor extends Function {
	readonly prototype: SVGElement;
}

export interface SVGGraphicsElement extends SVGElement {
	readonly transform: SVGAnimatedTransformList;
	readonly requiredExtensions: SVGStringList;
	readonly systemLanguage: SVGStringList;
}

export interface SVGGraphicsElementConstructor extends Function {
	readonly prototype: SVGGraphicsElement;
}

export interface SVGGeometryElement extends SVGGraphicsElement {
	readonly pathLength: SVGAnimatedNumber;
	isPointInFill(point?: DOMPointInit): boolean;
	isPointInStroke(point?: DOMPointInit): boolean;
	getTotalLength(): number;
}

export interface SVGGeometryElementConstructor extends Function {
	readonly prototype: SVGGeometryElement;
}

export interface SVGNumber {
	value: number;
}

export interface SVGNumberConstructor extends Function {
	readonly prototype: SVGNumber;
}

export interface SVGLength {
	readonly unitType: number;
	value: number;
	valueInSpecifiedUnits: number;
	valueAsString: string;
	newValueSpecifiedUnits(unitType: number, valueInSpecifiedUnits: number): void;
	convertToSpecifiedUnits(unitType: number): void;
}

export interface SVGLengthConstructor extends Function {
	readonly prototype: SVGLength;
}

export interface SVGAngle {
	readonly unitType: number;
	value: number;
	valueInSpecifiedUnits: number;
	valueAsString: string;
	newValueSpecifiedUnits(unitType: number, valueInSpecifiedUnits: number): void;
	convertToSpecifiedUnits(unitType: number): void;
}

export interface SVGAngleConstructor extends Function {
	readonly prototype: SVGAngle;
}

export interface SVGNumberList {
	readonly length: number;
	readonly numberOfItems: number;
	clear(): void;
	initialize(newItem: SVGNumber): SVGNumber;
	getItem(index: number): SVGNumber;
	insertItemBefore(newItem: SVGNumber, index: number): SVGNumber;
	replaceItem(newItem: SVGNumber, index: number): SVGNumber;
	removeItem(index: number): SVGNumber;
	appendItem(newItem: SVGNumber): SVGNumber;
}

export interface SVGNumberListConstructor extends Function {
	readonly prototype: SVGNumberList;
}

export interface SVGLengthList {
	readonly length: number;
	readonly numberOfItems: number;
	clear(): void;
	initialize(newItem: SVGLength): SVGLength;
	getItem(index: number): SVGLength;
	insertItemBefore(newItem: SVGLength, index: number): SVGLength;
	replaceItem(newItem: SVGLength, index: number): SVGLength;
	removeItem(index: number): SVGLength;
	appendItem(newItem: SVGLength): SVGLength;
}

export interface SVGLengthListConstructor extends Function {
	readonly prototype: SVGLengthList;
}

export interface SVGStringList {
	readonly length: number;
	readonly numberOfItems: number;
	clear(): void;
	initialize(newItem: string): string;
	getItem(index: number): string;
	insertItemBefore(newItem: string, index: number): string;
	replaceItem(newItem: string, index: number): string;
	removeItem(index: number): string;
	appendItem(newItem: string): string;
}

export interface SVGStringListConstructor extends Function {
	readonly prototype: SVGStringList;
}

export interface SVGAnimatedBoolean {
	baseVal: boolean;
	readonly animVal: boolean;
}

export interface SVGAnimatedBooleanConstructor extends Function {
	readonly prototype: SVGAnimatedBoolean;
}

export interface SVGAnimatedEnumeration {
	baseVal: number;
	readonly animVal: number;
}

export interface SVGAnimatedEnumerationConstructor extends Function {
	readonly prototype: SVGAnimatedEnumeration;
}

export interface SVGAnimatedInteger {
	baseVal: number;
	readonly animVal: number;
}

export interface SVGAnimatedIntegerConstructor extends Function {
	readonly prototype: SVGAnimatedInteger;
}

export interface SVGAnimatedNumber {
	baseVal: number;
	readonly animVal: number;
}

export interface SVGAnimatedNumberConstructor extends Function {
	readonly prototype: SVGAnimatedNumber;
}

export interface SVGAnimatedLength {
	readonly baseVal: SVGLength;
	readonly animVal: SVGLength;
}

export interface SVGAnimatedLengthConstructor extends Function {
	readonly prototype: SVGAnimatedLength;
}

export interface SVGAnimatedAngle {
	readonly baseVal: SVGAngle;
	readonly animVal: SVGAngle;
}

export interface SVGAnimatedAngleConstructor extends Function {
	readonly prototype: SVGAnimatedAngle;
}

export interface SVGAnimatedString {
	baseVal: string | TrustedScriptURL;
	readonly animVal: string;
}

export interface SVGAnimatedStringConstructor extends Function {
	readonly prototype: SVGAnimatedString;
}

export interface SVGAnimatedRect {

}

export interface SVGAnimatedRectConstructor extends Function {
	readonly prototype: SVGAnimatedRect;
}

