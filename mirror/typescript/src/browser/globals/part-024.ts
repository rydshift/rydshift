// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { CSSRule } from "./part-008.ts";
import type { Event, EventTarget, Node } from "./part-021.ts";
import type { Document, DocumentFragment } from "./part-022.ts";
import type { Element } from "./part-023.ts";
import type { ExtendableEvent, WindowClient } from "./part-025.ts";
import type { URL } from "./part-038.ts";
import type { AddressInit } from "./part-039.ts";
import type { DOMMatrixInit, DOMPointInit, DOMQuadInit, DOMRectInit } from "./part-042.ts";
import type { PaymentDelegation, PaymentDetailsModifier, PaymentMethodData, PaymentRequestDetailsUpdate, PaymentRequestEventInit, PaymentShippingOption } from "./part-049.ts";
import type { ResizeObserverOptions, SecurityPolicyViolationEventDisposition, SecurityPolicyViolationEventInit } from "./part-052.ts";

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

export interface SecurityPolicyViolationEvent extends Event {
	readonly documentURI: string;
	readonly referrer: string;
	readonly blockedURI: string;
	readonly effectiveDirective: string;
	readonly violatedDirective: string;
	readonly originalPolicy: string;
	readonly sourceFile: string;
	readonly sample: string;
	readonly disposition: SecurityPolicyViolationEventDisposition;
	readonly statusCode: number;
	readonly lineNumber: number;
	readonly columnNumber: number;
}

export interface SecurityPolicyViolationEventConstructor extends Function {
	new (type: string, eventInitDict?: SecurityPolicyViolationEventInit): SecurityPolicyViolationEvent;
	readonly prototype: SecurityPolicyViolationEvent;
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

export interface WEBGL_color_buffer_float {

}

export interface WEBGL_color_buffer_floatConstructor extends Function {
	readonly prototype: WEBGL_color_buffer_float;
}

export interface WEBGL_compressed_texture_pvrtc {

}

export interface WEBGL_compressed_texture_pvrtcConstructor extends Function {
	readonly prototype: WEBGL_compressed_texture_pvrtc;
}

export interface ResizeObserver {
	observe(target: Element, options?: ResizeObserverOptions): void;
	unobserve(target: Element): void;
	disconnect(): void;
}

export interface ResizeObserverConstructor extends Function {
	new (callback: Function): ResizeObserver;
	readonly prototype: ResizeObserver;
}

export interface ResizeObserverEntry {
	readonly target: Element;
	readonly contentRect: DOMRectReadOnly;
	readonly borderBoxSize: Iterable<ResizeObserverSize>;
	readonly contentBoxSize: Iterable<ResizeObserverSize>;
	readonly devicePixelContentBoxSize?: Iterable<ResizeObserverSize>;
}

export interface ResizeObserverEntryConstructor extends Function {
	readonly prototype: ResizeObserverEntry;
}

export interface ResizeObserverSize {
	readonly inlineSize: number;
	readonly blockSize: number;
}

export interface ResizeObserverSizeConstructor extends Function {
	readonly prototype: ResizeObserverSize;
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

export interface CSSPseudoElement {
	readonly type: string;
	readonly element: Element;
	readonly parent: Element | CSSPseudoElement;
	pseudo(type: string): CSSPseudoElement | null;
}

export interface CSSPseudoElementConstructor extends Function {
	readonly prototype: CSSPseudoElement;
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

export interface ViewTransition {
	readonly updateCallbackDone: Promise<void>;
	readonly ready: Promise<void>;
	readonly finished: Promise<void>;
	skipTransition(): void;
	readonly types?: ViewTransitionTypeSet;
	readonly transitionRoot?: Element;
}

export interface ViewTransitionConstructor extends Function {
	readonly prototype: ViewTransition;
}

export interface ViewTransitionTypeSet {
	readonly size: number;
	has(value: string): boolean;
	values(): IterableIterator<string>;
	add(value: string): ViewTransitionTypeSet;
	delete(value: string): boolean;
	clear(): void;
}

export interface ViewTransitionTypeSetConstructor extends Function {
	readonly prototype: ViewTransitionTypeSet;
}

export interface CSSViewTransitionRule extends CSSRule {
	readonly navigation: string;
	readonly types: Iterable<string>;
}

export interface CSSViewTransitionRuleConstructor extends Function {
	readonly prototype: CSSViewTransitionRule;
}

export interface DOMPointReadOnly {
	readonly x: number;
	readonly y: number;
	readonly z: number;
	readonly w: number;
	matrixTransform(matrix?: DOMMatrixInit): DOMPoint;
	toJSON(): unknown;
}

export interface DOMPointReadOnlyConstructor extends Function {
	new (x?: number, y?: number, z?: number, w?: number): DOMPointReadOnly;
	readonly prototype: DOMPointReadOnly;
	fromPoint(other?: DOMPointInit): DOMPointReadOnly;
}

export interface DOMPoint extends Omit<DOMPointReadOnly, "x" | "y" | "z" | "w"> {
	x: number;
	y: number;
	z: number;
	w: number;
}

export interface DOMPointConstructor extends Function {
	new (x?: number, y?: number, z?: number, w?: number): DOMPoint;
	readonly prototype: DOMPoint;
	fromPoint(other?: DOMPointInit): DOMPoint;
}

export interface DOMRectReadOnly {
	readonly x: number;
	readonly y: number;
	readonly width: number;
	readonly height: number;
	readonly top: number;
	readonly right: number;
	readonly bottom: number;
	readonly left: number;
	toJSON(): unknown;
}

export interface DOMRectReadOnlyConstructor extends Function {
	new (x?: number, y?: number, width?: number, height?: number): DOMRectReadOnly;
	readonly prototype: DOMRectReadOnly;
	fromRect(other?: DOMRectInit): DOMRectReadOnly;
}

export interface DOMRect extends Omit<DOMRectReadOnly, "x" | "y" | "width" | "height"> {
	x: number;
	y: number;
	width: number;
	height: number;
}

export interface DOMRectConstructor extends Function {
	new (x?: number, y?: number, width?: number, height?: number): DOMRect;
	readonly prototype: DOMRect;
	fromRect(other?: DOMRectInit): DOMRect;
}

export interface DOMRectList {
	readonly length: number;
	item(index: number): DOMRect | null;
}

export interface DOMRectListConstructor extends Function {
	readonly prototype: DOMRectList;
}

export interface DOMQuad {
	readonly p1: DOMPoint;
	readonly p2: DOMPoint;
	readonly p3: DOMPoint;
	readonly p4: DOMPoint;
	getBounds(): DOMRect;
	toJSON(): unknown;
}

export interface DOMQuadConstructor extends Function {
	new (p1?: DOMPointInit, p2?: DOMPointInit, p3?: DOMPointInit, p4?: DOMPointInit): DOMQuad;
	readonly prototype: DOMQuad;
	fromRect(other?: DOMRectInit): DOMQuad;
	fromQuad(other?: DOMQuadInit): DOMQuad;
}

export interface DOMMatrixReadOnly {
	readonly a: number;
	readonly b: number;
	readonly c: number;
	readonly d: number;
	readonly e: number;
	readonly f: number;
	readonly m11: number;
	readonly m12: number;
	readonly m13: number;
	readonly m14: number;
	readonly m21: number;
	readonly m22: number;
	readonly m23: number;
	readonly m24: number;
	readonly m31: number;
	readonly m32: number;
	readonly m33: number;
	readonly m34: number;
	readonly m41: number;
	readonly m42: number;
	readonly m43: number;
	readonly m44: number;
	readonly is2D: boolean;
	readonly isIdentity: boolean;
	translate(tx?: number, ty?: number, tz?: number): DOMMatrix;
	scale(scaleX?: number, scaleY?: number, scaleZ?: number, originX?: number, originY?: number, originZ?: number): DOMMatrix;
	scaleNonUniform?(scaleX?: number, scaleY?: number): DOMMatrix;
	scale3d(scale?: number, originX?: number, originY?: number, originZ?: number): DOMMatrix;
	rotate(rotX?: number, rotY?: number, rotZ?: number): DOMMatrix;
	rotateFromVector(x?: number, y?: number): DOMMatrix;
	rotateAxisAngle(x?: number, y?: number, z?: number, angle?: number): DOMMatrix;
	skewX(sx?: number): DOMMatrix;
	skewY(sy?: number): DOMMatrix;
	multiply(other?: DOMMatrixInit): DOMMatrix;
	flipX(): DOMMatrix;
	flipY(): DOMMatrix;
	inverse(): DOMMatrix;
	transformPoint(point?: DOMPointInit): DOMPoint;
	toFloat32Array(): unknown;
	toFloat64Array(): unknown;
	toJSON(): unknown;
}

export interface DOMMatrixReadOnlyConstructor extends Function {
	new (init?: string | Iterable<number>): DOMMatrixReadOnly;
	readonly prototype: DOMMatrixReadOnly;
	fromMatrix(other?: DOMMatrixInit): DOMMatrixReadOnly;
	fromFloat32Array(array32: unknown): DOMMatrixReadOnly;
	fromFloat64Array(array64: unknown): DOMMatrixReadOnly;
}

export interface DOMMatrix extends Omit<DOMMatrixReadOnly, "a" | "b" | "c" | "d" | "e" | "f" | "m11" | "m12" | "m13" | "m14" | "m21" | "m22" | "m23" | "m24" | "m31" | "m32" | "m33" | "m34" | "m41" | "m42" | "m43" | "m44"> {
	a: number;
	b: number;
	c: number;
	d: number;
	e: number;
	f: number;
	m11: number;
	m12: number;
	m13: number;
	m14: number;
	m21: number;
	m22: number;
	m23: number;
	m24: number;
	m31: number;
	m32: number;
	m33: number;
	m34: number;
	m41: number;
	m42: number;
	m43: number;
	m44: number;
	multiplySelf(other?: DOMMatrixInit): DOMMatrix;
	preMultiplySelf(other?: DOMMatrixInit): DOMMatrix;
	translateSelf(tx?: number, ty?: number, tz?: number): DOMMatrix;
	scaleSelf(scaleX?: number, scaleY?: number, scaleZ?: number, originX?: number, originY?: number, originZ?: number): DOMMatrix;
	scale3dSelf(scale?: number, originX?: number, originY?: number, originZ?: number): DOMMatrix;
	rotateSelf(rotX?: number, rotY?: number, rotZ?: number): DOMMatrix;
	rotateFromVectorSelf(x?: number, y?: number): DOMMatrix;
	rotateAxisAngleSelf(x?: number, y?: number, z?: number, angle?: number): DOMMatrix;
	skewXSelf(sx?: number): DOMMatrix;
	skewYSelf(sy?: number): DOMMatrix;
	invertSelf(): DOMMatrix;
	setMatrixValue(transformList: string): DOMMatrix;
}

export interface DOMMatrixConstructor extends Function {
	new (init?: string | Iterable<number>): DOMMatrix;
	readonly prototype: DOMMatrix;
	fromMatrix(other?: DOMMatrixInit): DOMMatrix;
	fromFloat32Array(array32: unknown): DOMMatrix;
	fromFloat64Array(array64: unknown): DOMMatrix;
}

