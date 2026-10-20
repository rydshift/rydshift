// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { CSSStyleSheet } from "./part-008.ts";
import type { SVGAngle, SVGAnimatedAngle, SVGAnimatedEnumeration, SVGAnimatedLength, SVGAnimatedLengthList, SVGAnimatedNumberList, SVGAnimatedRect, SVGAnimatedString, SVGElement, SVGGeometryElement, SVGGraphicsElement, SVGLength, SVGNumber } from "./part-018.ts";
import type { Element } from "./part-023.ts";
import type { DOMMatrix2DInit, DOMPointInit } from "./part-042.ts";

export interface SVGSVGElement extends SVGGraphicsElement {
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	currentScale: number;
	deselectAll(): void;
	createSVGNumber(): SVGNumber;
	createSVGLength(): SVGLength;
	createSVGAngle(): SVGAngle;
	createSVGTransform(): SVGTransform;
	createSVGTransformFromMatrix(matrix?: DOMMatrix2DInit): SVGTransform;
	getElementById(elementId: string): Element | null;
	suspendRedraw(maxWaitMilliseconds: number): number;
	unsuspendRedraw(suspendHandleID: number): void;
	unsuspendRedrawAll(): void;
	forceRedraw(): void;
	pauseAnimations(): void;
	unpauseAnimations(): void;
	animationsPaused(): boolean;
	getCurrentTime(): number;
	setCurrentTime(seconds: number): void;
	readonly viewBox: SVGAnimatedRect;
	readonly preserveAspectRatio: SVGAnimatedPreserveAspectRatio;
	onafterprint: unknown;
	onbeforeprint: unknown;
	onbeforeunload?: unknown;
	onhashchange: unknown;
	onlanguagechange: unknown;
	onmessage: unknown;
	onmessageerror: unknown;
	onoffline: unknown;
	ononline: unknown;
	onpagehide: unknown;
	onpagereveal?: unknown;
	onpageshow: unknown;
	onpageswap?: unknown;
	onpopstate: unknown;
	onrejectionhandled: unknown;
	onstorage: unknown;
	onunhandledrejection: unknown;
	onunload: unknown;
	ongamepadconnected?: unknown;
	ongamepaddisconnected?: unknown;
}

export interface SVGSVGElementConstructor extends Function {
	readonly prototype: SVGSVGElement;
}

export interface SVGGElement extends SVGGraphicsElement {

}

export interface SVGGElementConstructor extends Function {
	readonly prototype: SVGGElement;
}

export interface SVGDefsElement extends SVGGraphicsElement {

}

export interface SVGDefsElementConstructor extends Function {
	readonly prototype: SVGDefsElement;
}

export interface SVGDescElement extends SVGElement {

}

export interface SVGDescElementConstructor extends Function {
	readonly prototype: SVGDescElement;
}

export interface SVGMetadataElement extends SVGElement {

}

export interface SVGMetadataElementConstructor extends Function {
	readonly prototype: SVGMetadataElement;
}

export interface SVGTitleElement extends SVGElement {

}

export interface SVGTitleElementConstructor extends Function {
	readonly prototype: SVGTitleElement;
}

export interface SVGSymbolElement extends SVGGraphicsElement {
	readonly viewBox: SVGAnimatedRect;
	readonly preserveAspectRatio: SVGAnimatedPreserveAspectRatio;
}

export interface SVGSymbolElementConstructor extends Function {
	readonly prototype: SVGSymbolElement;
}

export interface SVGUseElement extends SVGGraphicsElement {
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly href: SVGAnimatedString;
}

export interface SVGUseElementConstructor extends Function {
	readonly prototype: SVGUseElement;
}

export interface SVGSwitchElement extends SVGGraphicsElement {

}

export interface SVGSwitchElementConstructor extends Function {
	readonly prototype: SVGSwitchElement;
}

export interface SVGStyleElement extends SVGElement {
	type: string;
	media: string;
	title: string;
	disabled: boolean;
	readonly sheet: CSSStyleSheet | null;
}

export interface SVGStyleElementConstructor extends Function {
	readonly prototype: SVGStyleElement;
}

export interface SVGTransform {
	readonly type: number;
	readonly angle: number;
	setMatrix(matrix?: DOMMatrix2DInit): void;
	setTranslate(tx: number, ty: number): void;
	setScale(sx: number, sy: number): void;
	setRotate(angle: number, cx: number, cy: number): void;
	setSkewX(angle: number): void;
	setSkewY(angle: number): void;
}

export interface SVGTransformConstructor extends Function {
	readonly prototype: SVGTransform;
}

export interface SVGTransformList {
	readonly length: number;
	readonly numberOfItems: number;
	clear(): void;
	initialize(newItem: SVGTransform): SVGTransform;
	getItem(index: number): SVGTransform;
	insertItemBefore(newItem: SVGTransform, index: number): SVGTransform;
	replaceItem(newItem: SVGTransform, index: number): SVGTransform;
	removeItem(index: number): SVGTransform;
	appendItem(newItem: SVGTransform): SVGTransform;
	createSVGTransformFromMatrix(matrix?: DOMMatrix2DInit): SVGTransform;
	consolidate(): SVGTransform | null;
}

export interface SVGTransformListConstructor extends Function {
	readonly prototype: SVGTransformList;
}

export interface SVGAnimatedTransformList {
	readonly baseVal: SVGTransformList;
	readonly animVal: SVGTransformList;
}

export interface SVGAnimatedTransformListConstructor extends Function {
	readonly prototype: SVGAnimatedTransformList;
}

export interface SVGPreserveAspectRatio {
	align: number;
	meetOrSlice: number;
}

export interface SVGPreserveAspectRatioConstructor extends Function {
	readonly prototype: SVGPreserveAspectRatio;
}

export interface SVGAnimatedPreserveAspectRatio {
	readonly baseVal: SVGPreserveAspectRatio;
	readonly animVal: SVGPreserveAspectRatio;
}

export interface SVGAnimatedPreserveAspectRatioConstructor extends Function {
	readonly prototype: SVGAnimatedPreserveAspectRatio;
}

export interface SVGRectElement extends SVGGeometryElement {
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly rx: SVGAnimatedLength;
	readonly ry: SVGAnimatedLength;
}

export interface SVGRectElementConstructor extends Function {
	readonly prototype: SVGRectElement;
}

export interface SVGCircleElement extends SVGGeometryElement {
	readonly cx: SVGAnimatedLength;
	readonly cy: SVGAnimatedLength;
	readonly r: SVGAnimatedLength;
}

export interface SVGCircleElementConstructor extends Function {
	readonly prototype: SVGCircleElement;
}

export interface SVGEllipseElement extends SVGGeometryElement {
	readonly cx: SVGAnimatedLength;
	readonly cy: SVGAnimatedLength;
	readonly rx: SVGAnimatedLength;
	readonly ry: SVGAnimatedLength;
}

export interface SVGEllipseElementConstructor extends Function {
	readonly prototype: SVGEllipseElement;
}

export interface SVGLineElement extends SVGGeometryElement {
	readonly x1: SVGAnimatedLength;
	readonly y1: SVGAnimatedLength;
	readonly x2: SVGAnimatedLength;
	readonly y2: SVGAnimatedLength;
}

export interface SVGLineElementConstructor extends Function {
	readonly prototype: SVGLineElement;
}

export interface SVGPointList {
	readonly length: number;
	readonly numberOfItems: number;
	clear(): void;
}

export interface SVGPointListConstructor extends Function {
	readonly prototype: SVGPointList;
}

export interface SVGPolylineElement extends SVGGeometryElement {
	readonly points: SVGPointList;
	readonly animatedPoints: SVGPointList;
}

export interface SVGPolylineElementConstructor extends Function {
	readonly prototype: SVGPolylineElement;
}

export interface SVGPolygonElement extends SVGGeometryElement {
	readonly points: SVGPointList;
	readonly animatedPoints: SVGPointList;
}

export interface SVGPolygonElementConstructor extends Function {
	readonly prototype: SVGPolygonElement;
}

export interface SVGTextContentElement extends SVGGraphicsElement {
	readonly textLength: SVGAnimatedLength;
	readonly lengthAdjust: SVGAnimatedEnumeration;
	getNumberOfChars(): number;
	getComputedTextLength(): number;
	getSubStringLength(charnum: number, nchars: number): number;
	getRotationOfChar(charnum: number): number;
	getCharNumAtPosition(point?: DOMPointInit): number;
	selectSubString(charnum: number, nchars: number): void;
}

export interface SVGTextContentElementConstructor extends Function {
	readonly prototype: SVGTextContentElement;
}

export interface SVGTextPositioningElement extends SVGTextContentElement {
	readonly x: SVGAnimatedLengthList;
	readonly y: SVGAnimatedLengthList;
	readonly dx: SVGAnimatedLengthList;
	readonly dy: SVGAnimatedLengthList;
	readonly rotate: SVGAnimatedNumberList;
}

export interface SVGTextPositioningElementConstructor extends Function {
	readonly prototype: SVGTextPositioningElement;
}

export interface SVGTextElement extends SVGTextPositioningElement {

}

export interface SVGTextElementConstructor extends Function {
	readonly prototype: SVGTextElement;
}

export interface SVGTSpanElement extends SVGTextPositioningElement {

}

export interface SVGTSpanElementConstructor extends Function {
	readonly prototype: SVGTSpanElement;
}

export interface SVGTextPathElement extends SVGTextContentElement {
	readonly startOffset: SVGAnimatedLength;
	readonly method: SVGAnimatedEnumeration;
	readonly spacing: SVGAnimatedEnumeration;
	readonly href: SVGAnimatedString;
}

export interface SVGTextPathElementConstructor extends Function {
	readonly prototype: SVGTextPathElement;
}

export interface SVGImageElement extends SVGGraphicsElement {
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
	readonly preserveAspectRatio: SVGAnimatedPreserveAspectRatio;
	crossOrigin: string | null;
	readonly href: SVGAnimatedString;
}

export interface SVGImageElementConstructor extends Function {
	readonly prototype: SVGImageElement;
}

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

