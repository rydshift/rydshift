// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { SVGAnimatedEnumeration, SVGAnimatedLength, SVGElement } from "./part-001.ts";
import type { SVGAnimatedTransformList } from "./part-002.ts";
import type { CSSGroupingRule, CSSRule, CSSStyleDeclaration } from "./part-007.ts";
import type { Event, Node } from "./part-008.ts";
import type { AbstractRange, Element } from "./part-010.ts";
import type { DOMMatrix } from "./part-014.ts";
import type { URL } from "./part-029.ts";
import type { Animation } from "./part-030.ts";
import type { CSSMathOperator, CSSNumericType } from "./part-041.ts";
import type { FunctionParameter } from "./part-043.ts";
import type { HighlightHitResult, HighlightType, HighlightsFromPointOptions } from "./part-045.ts";
import type { TransitionEventInit } from "./part-054.ts";

export interface Highlight {
	readonly size: number;
	has(value: AbstractRange): boolean;
	values(): IterableIterator<AbstractRange>;
	add(value: AbstractRange): Highlight;
	delete(value: AbstractRange): boolean;
	clear(): void;
	priority: number;
	type: HighlightType;
}

export interface HighlightConstructor extends Function {
	new (...initialRanges: AbstractRange[]): Highlight;
	readonly prototype: Highlight;
}

export interface HighlightRegistry {
	readonly size: number;
	get(key: string): Highlight | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, Highlight]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<Highlight>;
	set(key: string, value: Highlight): HighlightRegistry;
	delete(key: string): boolean;
	clear(): void;
	highlightsFromPoint?(x: number, y: number, options?: HighlightsFromPointOptions): Iterable<HighlightHitResult>;
}

export interface HighlightRegistryConstructor extends Function {
	readonly prototype: HighlightRegistry;
}

export interface SVGClipPathElement extends SVGElement {
	readonly clipPathUnits: SVGAnimatedEnumeration;
	readonly transform: SVGAnimatedTransformList;
}

export interface SVGClipPathElementConstructor extends Function {
	readonly prototype: SVGClipPathElement;
}

export interface SVGMaskElement extends SVGElement {
	readonly maskUnits: SVGAnimatedEnumeration;
	readonly maskContentUnits: SVGAnimatedEnumeration;
	readonly x: SVGAnimatedLength;
	readonly y: SVGAnimatedLength;
	readonly width: SVGAnimatedLength;
	readonly height: SVGAnimatedLength;
}

export interface SVGMaskElementConstructor extends Function {
	readonly prototype: SVGMaskElement;
}

export interface CSSFunctionRule extends CSSGroupingRule {
	readonly name: string;
	getParameters(): Iterable<FunctionParameter>;
	readonly returnType: string;
}

export interface CSSFunctionRuleConstructor extends Function {
	readonly prototype: CSSFunctionRule;
}

export interface CSSFunctionDescriptors extends CSSStyleDeclaration {
	result: string;
}

export interface CSSFunctionDescriptorsConstructor extends Function {
	readonly prototype: CSSFunctionDescriptors;
}

export interface CSSFunctionDeclarations extends CSSRule {
	readonly style: CSSFunctionDescriptors;
}

export interface CSSFunctionDeclarationsConstructor extends Function {
	readonly prototype: CSSFunctionDeclarations;
}

export interface CSSNestedDeclarations extends CSSRule {
	readonly style: CSSStyleDeclaration;
}

export interface CSSNestedDeclarationsConstructor extends Function {
	readonly prototype: CSSNestedDeclarations;
}

export interface CSSPropertyRule extends CSSRule {
	readonly name: string;
	readonly syntax: string;
	readonly inherits: boolean;
	readonly initialValue: string | null;
}

export interface CSSPropertyRuleConstructor extends Function {
	readonly prototype: CSSPropertyRule;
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

export interface SnapEvent extends Event {
	readonly snapTargetBlock: Node | null;
	readonly snapTargetInline: Node | null;
}

export interface SnapEventConstructor extends Function {
	readonly prototype: SnapEvent;
}

export interface TransitionEvent extends Event {
	readonly propertyName: string;
	readonly elapsedTime: number;
	readonly pseudoElement: string;
	readonly animation?: CSSTransition | null;
}

export interface TransitionEventConstructor extends Function {
	new (type: string, transitionEventInitDict?: TransitionEventInit): TransitionEvent;
	readonly prototype: TransitionEvent;
}

export interface CSSStartingStyleRule extends CSSGroupingRule {

}

export interface CSSStartingStyleRuleConstructor extends Function {
	readonly prototype: CSSStartingStyleRule;
}

export interface CSSTransition extends Animation {
	readonly transitionProperty: string;
}

export interface CSSTransitionConstructor extends Function {
	readonly prototype: CSSTransition;
}

export interface CSSStyleValue {

}

export interface CSSStyleValueConstructor extends Function {
	readonly prototype: CSSStyleValue;
	parse(property: string | URL, cssText: string | URL): CSSStyleValue;
	parseAll(property: string | URL, cssText: string | URL): Iterable<CSSStyleValue>;
}

export interface StylePropertyMapReadOnly {
	entries(): IterableIterator<[string, Iterable<CSSStyleValue>]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<Iterable<CSSStyleValue>>;
	get(property: string | URL): CSSStyleValue | undefined;
	getAll(property: string | URL): Iterable<CSSStyleValue>;
	has(property: string | URL): boolean;
	readonly size: number;
}

export interface StylePropertyMapReadOnlyConstructor extends Function {
	readonly prototype: StylePropertyMapReadOnly;
}

export interface StylePropertyMap extends StylePropertyMapReadOnly {
	set(property: string | URL, ...values: (CSSStyleValue | string | URL)[]): void;
	append(property: string | URL, ...values: (CSSStyleValue | string | URL)[]): void;
	delete(property: string | URL): void;
	clear(): void;
}

export interface StylePropertyMapConstructor extends Function {
	readonly prototype: StylePropertyMap;
}

export interface CSSUnparsedValue extends CSSStyleValue {
	values(): IterableIterator<string | CSSVariableReferenceValue>;
	readonly length: number;
}

export interface CSSUnparsedValueConstructor extends Function {
	new (members: Iterable<string | URL | CSSVariableReferenceValue>): CSSUnparsedValue;
	readonly prototype: CSSUnparsedValue;
}

export interface CSSVariableReferenceValue {
	variable: string;
	readonly fallback: CSSUnparsedValue | null;
}

export interface CSSVariableReferenceValueConstructor extends Function {
	new (variable: string | URL, fallback?: CSSUnparsedValue | null): CSSVariableReferenceValue;
	readonly prototype: CSSVariableReferenceValue;
}

export interface CSSKeywordValue extends CSSStyleValue {
	value: string;
}

export interface CSSKeywordValueConstructor extends Function {
	new (value: string | URL): CSSKeywordValue;
	readonly prototype: CSSKeywordValue;
}

export interface CSSNumericValue extends CSSStyleValue {
	add(...values: (number | CSSNumericValue)[]): CSSNumericValue;
	sub(...values: (number | CSSNumericValue)[]): CSSNumericValue;
	mul(...values: (number | CSSNumericValue)[]): CSSNumericValue;
	div(...values: (number | CSSNumericValue)[]): CSSNumericValue;
	min(...values: (number | CSSNumericValue)[]): CSSNumericValue;
	max(...values: (number | CSSNumericValue)[]): CSSNumericValue;
	equals(...value: (number | CSSNumericValue)[]): boolean;
	to(unit: string | URL): CSSUnitValue;
	toSum(...units: (string | URL)[]): CSSMathSum;
	type(): CSSNumericType;
}

export interface CSSNumericValueConstructor extends Function {
	readonly prototype: CSSNumericValue;
	parse(cssText: string | URL): CSSNumericValue;
}

export interface CSSUnitValue extends CSSNumericValue {
	value: number;
	readonly unit: string;
}

export interface CSSUnitValueConstructor extends Function {
	new (value: number, unit: string | URL): CSSUnitValue;
	readonly prototype: CSSUnitValue;
}

export interface CSSMathValue extends CSSNumericValue {
	readonly operator: CSSMathOperator;
}

export interface CSSMathValueConstructor extends Function {
	readonly prototype: CSSMathValue;
}

export interface CSSMathSum extends CSSMathValue {
	readonly values: CSSNumericArray;
}

export interface CSSMathSumConstructor extends Function {
	new (...args: (number | CSSNumericValue)[]): CSSMathSum;
	readonly prototype: CSSMathSum;
}

export interface CSSMathProduct extends CSSMathValue {
	readonly values: CSSNumericArray;
}

export interface CSSMathProductConstructor extends Function {
	new (...args: (number | CSSNumericValue)[]): CSSMathProduct;
	readonly prototype: CSSMathProduct;
}

export interface CSSMathNegate extends CSSMathValue {
	readonly value: CSSNumericValue;
}

export interface CSSMathNegateConstructor extends Function {
	new (arg: number | CSSNumericValue): CSSMathNegate;
	readonly prototype: CSSMathNegate;
}

export interface CSSMathInvert extends CSSMathValue {
	readonly value: CSSNumericValue;
}

export interface CSSMathInvertConstructor extends Function {
	new (arg: number | CSSNumericValue): CSSMathInvert;
	readonly prototype: CSSMathInvert;
}

export interface CSSMathMin extends CSSMathValue {
	readonly values: CSSNumericArray;
}

export interface CSSMathMinConstructor extends Function {
	new (...args: (number | CSSNumericValue)[]): CSSMathMin;
	readonly prototype: CSSMathMin;
}

export interface CSSMathMax extends CSSMathValue {
	readonly values: CSSNumericArray;
}

export interface CSSMathMaxConstructor extends Function {
	new (...args: (number | CSSNumericValue)[]): CSSMathMax;
	readonly prototype: CSSMathMax;
}

export interface CSSMathClamp extends CSSMathValue {
	readonly lower: CSSNumericValue;
	readonly value: CSSNumericValue;
	readonly upper: CSSNumericValue;
}

export interface CSSMathClampConstructor extends Function {
	new (lower: number | CSSNumericValue, value: number | CSSNumericValue, upper: number | CSSNumericValue): CSSMathClamp;
	readonly prototype: CSSMathClamp;
}

export interface CSSNumericArray {
	values(): IterableIterator<CSSNumericValue>;
	readonly length: number;
}

export interface CSSNumericArrayConstructor extends Function {
	readonly prototype: CSSNumericArray;
}

export interface CSSTransformValue extends CSSStyleValue {
	values(): IterableIterator<CSSTransformComponent>;
	readonly length: number;
	readonly is2D: boolean;
	toMatrix(): DOMMatrix;
}

export interface CSSTransformValueConstructor extends Function {
	new (transforms: Iterable<CSSTransformComponent>): CSSTransformValue;
	readonly prototype: CSSTransformValue;
}

export interface CSSTransformComponent {
	is2D: boolean;
	toMatrix(): DOMMatrix;
}

export interface CSSTransformComponentConstructor extends Function {
	readonly prototype: CSSTransformComponent;
}

export interface CSSTranslate extends CSSTransformComponent {
	x: CSSNumericValue;
	y: CSSNumericValue;
	z: CSSNumericValue;
}

export interface CSSTranslateConstructor extends Function {
	new (x: CSSNumericValue, y: CSSNumericValue, z?: CSSNumericValue): CSSTranslate;
	readonly prototype: CSSTranslate;
}

