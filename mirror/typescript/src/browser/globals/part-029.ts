// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { HostFunction } from "../globals.ts";
import type { Blob } from "./part-000.ts";
import type { SVGAnimatedNumber, SVGAnimatedString, SVGElement, SVGGeometryElement, SVGStringList } from "./part-001.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { StaticRange } from "./part-010.ts";
import type { DOMPoint } from "./part-013.ts";
import type { DataTransfer } from "./part-019.ts";
import type { Window } from "./part-020.ts";
import type { InputDeviceCapabilities } from "./part-022.ts";
import type { MediaSource } from "./part-023.ts";
import type { ReadableStream } from "./part-028.ts";
import type { Availability } from "./part-040.ts";
import type { CompositionEventInit } from "./part-041.ts";
import type { FocusEventInit } from "./part-043.ts";
import type { InputEventInit, KeyboardEventInit, LanguageDetectionResult, LanguageDetectorCreateCoreOptions, LanguageDetectorCreateOptions, LanguageDetectorDetectOptions } from "./part-046.ts";
import type { NavigatorUABrandVersion } from "./part-049.ts";
import type { QueuingStrategyInit } from "./part-051.ts";
import type { TouchEventInit, TouchInit, TouchType, TranslatorCreateCoreOptions, TranslatorCreateOptions, TranslatorTranslateOptions, TrustedTypePolicyOptions, UADataValues, UALowEntropyJSON, UIEventInit } from "./part-054.ts";

export interface TransformStreamDefaultController {
	readonly desiredSize: number | null;
	enqueue(chunk?: unknown): void;
	error(reason?: unknown): void;
	terminate(): void;
}

export interface TransformStreamDefaultControllerConstructor extends Function {
	readonly prototype: TransformStreamDefaultController;
}

export interface ByteLengthQueuingStrategy {
	readonly highWaterMark: number;
	readonly size: HostFunction;
}

export interface ByteLengthQueuingStrategyConstructor extends Function {
	new (init: QueuingStrategyInit): ByteLengthQueuingStrategy;
	readonly prototype: ByteLengthQueuingStrategy;
}

export interface CountQueuingStrategy {
	readonly highWaterMark: number;
	readonly size: HostFunction;
}

export interface CountQueuingStrategyConstructor extends Function {
	new (init: QueuingStrategyInit): CountQueuingStrategy;
	readonly prototype: CountQueuingStrategy;
}

export interface TimeEvent extends Event {
	readonly detail: number;
	initTimeEvent(typeArg: string, viewArg?: Window | null, detailArg?: number): void;
}

export interface TimeEventConstructor extends Function {
	readonly prototype: TimeEvent;
}

export interface SVGAnimationElement extends SVGElement {
	readonly targetElement: SVGElement | null;
	getStartTime(): number;
	getCurrentTime(): number;
	getSimpleDuration(): number;
	beginElement(): void;
	beginElementAt(offset: number): void;
	endElement(): void;
	endElementAt(offset: number): void;
	readonly requiredExtensions: SVGStringList;
	readonly systemLanguage: SVGStringList;
}

export interface SVGAnimationElementConstructor extends Function {
	readonly prototype: SVGAnimationElement;
}

export interface SVGAnimateElement extends SVGAnimationElement {

}

export interface SVGAnimateElementConstructor extends Function {
	readonly prototype: SVGAnimateElement;
}

export interface SVGSetElement extends SVGAnimationElement {

}

export interface SVGSetElementConstructor extends Function {
	readonly prototype: SVGSetElement;
}

export interface SVGAnimateMotionElement extends SVGAnimationElement {

}

export interface SVGAnimateMotionElementConstructor extends Function {
	readonly prototype: SVGAnimateMotionElement;
}

export interface SVGMPathElement extends SVGElement {
	readonly href: SVGAnimatedString;
}

export interface SVGMPathElementConstructor extends Function {
	readonly prototype: SVGMPathElement;
}

export interface SVGAnimateTransformElement extends SVGAnimationElement {

}

export interface SVGAnimateTransformElementConstructor extends Function {
	readonly prototype: SVGAnimateTransformElement;
}

export interface SVGPathElement extends SVGGeometryElement {
	readonly pathLength: SVGAnimatedNumber;
	getTotalLength(): number;
	getPointAtLength(distance: number): DOMPoint;
}

export interface SVGPathElementConstructor extends Function {
	readonly prototype: SVGPathElement;
}

export interface Touch {
	readonly identifier?: number;
	readonly target?: EventTarget;
	readonly screenX?: number;
	readonly screenY?: number;
	readonly clientX?: number;
	readonly clientY?: number;
	readonly pageX?: number;
	readonly pageY?: number;
	readonly radiusX?: number;
	readonly radiusY?: number;
	readonly rotationAngle?: number;
	readonly force?: number;
	readonly altitudeAngle?: number;
	readonly azimuthAngle?: number;
	readonly touchType?: TouchType;
}

export interface TouchConstructor extends Function {
	new (touchInitDict: TouchInit): Touch;
	readonly prototype: Touch;
}

export interface TouchList {
	readonly length: number;
	item(index: number): unknown;
}

export interface TouchListConstructor extends Function {
	readonly prototype: TouchList;
}

export interface TouchEvent extends UIEvent {
	readonly touches: unknown;
	readonly targetTouches: unknown;
	readonly changedTouches: unknown;
	readonly altKey: boolean;
	readonly metaKey: boolean;
	readonly ctrlKey: boolean;
	readonly shiftKey: boolean;
}

export interface TouchEventConstructor extends Function {
	new (type: string, eventInitDict?: TouchEventInit): TouchEvent;
	readonly prototype: TouchEvent;
}

export interface Translator {
	translate(input: string, options?: TranslatorTranslateOptions): Promise<string>;
	translateStreaming(input: string, options?: TranslatorTranslateOptions): ReadableStream;
	readonly sourceLanguage: string;
	readonly targetLanguage: string;
	measureInputUsage(input: string, options?: TranslatorTranslateOptions): Promise<number>;
	readonly inputQuota: number;
	destroy(): void;
}

export interface TranslatorConstructor extends Function {
	readonly prototype: Translator;
	create(options: TranslatorCreateOptions): Promise<Translator>;
	availability(options: TranslatorCreateCoreOptions): Promise<Availability>;
}

export interface LanguageDetector {
	detect(input: string, options?: LanguageDetectorDetectOptions): Promise<Iterable<LanguageDetectionResult>>;
	readonly expectedInputLanguages: Iterable<string> | null;
	measureInputUsage(input: string, options?: LanguageDetectorDetectOptions): Promise<number>;
	readonly inputQuota: number;
	destroy(): void;
}

export interface LanguageDetectorConstructor extends Function {
	readonly prototype: LanguageDetector;
	create(options?: LanguageDetectorCreateOptions): Promise<LanguageDetector>;
	availability(options?: LanguageDetectorCreateCoreOptions): Promise<Availability>;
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

export interface UIEvent extends Event {
	readonly view: Window | null;
	readonly detail: number;
	readonly sourceCapabilities?: InputDeviceCapabilities | null;
	initUIEvent(typeArg: string, bubblesArg?: boolean, cancelableArg?: boolean, viewArg?: Window | null, detailArg?: number): void;
	readonly which?: number;
}

export interface UIEventConstructor extends Function {
	new (type: string, eventInitDict?: UIEventInit): UIEvent;
	readonly prototype: UIEvent;
}

export interface FocusEvent extends UIEvent {
	readonly relatedTarget: EventTarget | null;
}

export interface FocusEventConstructor extends Function {
	new (type: string, eventInitDict?: FocusEventInit): FocusEvent;
	readonly prototype: FocusEvent;
}

export interface InputEvent extends UIEvent {
	readonly data: string | null;
	readonly isComposing?: boolean;
	readonly inputType: string;
	readonly dataTransfer: DataTransfer | null;
	getTargetRanges(): Iterable<StaticRange>;
}

export interface InputEventConstructor extends Function {
	new (type: string, eventInitDict?: InputEventInit): InputEvent;
	readonly prototype: InputEvent;
}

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

export interface URL {
	href: string;
	readonly origin: string;
	protocol: string;
	username: string;
	password: string;
	host: string;
	hostname: string;
	port: string;
	pathname: string;
	search: string;
	readonly searchParams: URLSearchParams;
	hash: string;
	toJSON(): string;
}

export interface URLConstructor extends Function {
	new (url: string | URL, base?: string | URL): URL;
	readonly prototype: URL;
	parse?(url: string | URL, base?: string | URL): URL | null;
	canParse(url: string | URL, base?: string | URL): boolean;
	createObjectURL(obj: Blob | MediaSource): string;
	revokeObjectURL(url: string): void;
}

export interface URLSearchParams {
	readonly size: number;
	append(name: string | URL, value: string | URL): void;
	delete(name: string | URL, value?: string | URL): void;
	get(name: string | URL): string | null;
	getAll(name: string | URL): Iterable<string>;
	has(name: string | URL, value?: string | URL): boolean;
	set(name: string | URL, value: string | URL): void;
	sort(): void;
	entries(): IterableIterator<[string, string]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<string>;
}

export interface URLSearchParamsConstructor extends Function {
	new (init?: Iterable<Iterable<string | URL>> | Record<string, string | URL> | string | URL): URLSearchParams;
	readonly prototype: URLSearchParams;
}

