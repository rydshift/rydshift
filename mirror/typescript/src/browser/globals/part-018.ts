// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { TrustedScriptURL } from "./part-005.ts";
import type { CSSStyleDeclaration } from "./part-008.ts";
import type { StylePropertyMap } from "./part-013.ts";
import type { SVGAnimatedTransformList, SVGSVGElement } from "./part-019.ts";
import type { EventTarget } from "./part-021.ts";
import type { Element } from "./part-023.ts";
import type { DOMStringMap } from "./part-028.ts";
import type { HTMLFormElement } from "./part-030.ts";
import type { CredentialCreationOptions, CredentialRequestOptions, DOMPointInit } from "./part-042.ts";
import type { FederatedCredentialInit, FocusOptions } from "./part-043.ts";
import type { PasswordCredentialData } from "./part-049.ts";
import type { WakeLockType } from "./part-054.ts";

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

export interface FederatedCredential extends Credential {
	readonly provider: string;
	readonly protocol: string | null;
	readonly name: string;
	readonly iconURL: string;
}

export interface FederatedCredentialConstructor extends Function {
	new (data: FederatedCredentialInit): FederatedCredential;
	readonly prototype: FederatedCredential;
}

export interface WakeLock {
	request(type?: WakeLockType): Promise<WakeLockSentinel>;
}

export interface WakeLockConstructor extends Function {
	readonly prototype: WakeLock;
}

export interface WakeLockSentinel extends EventTarget {
	readonly released?: boolean;
	readonly type: WakeLockType;
	release(): Promise<void>;
	onrelease: unknown;
}

export interface WakeLockSentinelConstructor extends Function {
	readonly prototype: WakeLockSentinel;
}

export interface SVGElement extends Omit<Element, "className"> {
	readonly className: SVGAnimatedString;
	readonly ownerSVGElement: SVGSVGElement | null;
	readonly viewportElement: SVGElement | null;
	readonly style: CSSStyleDeclaration;
	readonly attributeStyleMap?: StylePropertyMap;
	onselectstart?: unknown;
	onanimationstart: unknown;
	onanimationiteration: unknown;
	onanimationend: unknown;
	onanimationcancel?: unknown;
	ontransitionrun: unknown;
	ontransitionstart: unknown;
	ontransitionend: unknown;
	ontransitioncancel: unknown;
	onbeforexrselect?: unknown;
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
	ontouchstart?: unknown;
	ontouchend?: unknown;
	ontouchmove?: unknown;
	ontouchcancel?: unknown;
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
	readonly dataset: DOMStringMap;
	nonce: string;
	autofocus: boolean;
	tabIndex: number;
	focus(options?: FocusOptions): void;
	blur(): void;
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

export interface SVGAnimatedNumberList {
	readonly baseVal: SVGNumberList;
	readonly animVal: SVGNumberList;
}

export interface SVGAnimatedNumberListConstructor extends Function {
	readonly prototype: SVGAnimatedNumberList;
}

export interface SVGAnimatedLengthList {
	readonly baseVal: SVGLengthList;
	readonly animVal: SVGLengthList;
}

export interface SVGAnimatedLengthListConstructor extends Function {
	readonly prototype: SVGAnimatedLengthList;
}

export interface SVGUnitTypes {

}

export interface SVGUnitTypesConstructor extends Function {
	readonly prototype: SVGUnitTypes;
}

