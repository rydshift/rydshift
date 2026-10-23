// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it again.
import type { Credential } from "./part-004.ts";
import type { CSSGroupingRule, CSSRule, CSSRuleList, CSSStyleDeclaration, MediaList } from "./part-007.ts";
import type { Event, EventTarget } from "./part-008.ts";
import type { Animation } from "./part-030.ts";
import type { AnimationEventInit } from "./part-040.ts";
import type { CSSContainerCondition } from "./part-041.ts";
import type { ContentVisibilityAutoStateChangeEventInit } from "./part-042.ts";
import type { FederatedCredentialInit, FontFaceDescriptors, FontFaceLoadStatus, FontFaceSetLoadEventInit, FontFaceSetLoadStatus } from "./part-043.ts";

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

export interface CSSPositionTryRule extends CSSRule {
	readonly name: string;
	readonly style: CSSPositionTryDescriptors;
}

export interface CSSPositionTryRuleConstructor extends Function {
	readonly prototype: CSSPositionTryRule;
}

export interface CSSPositionTryDescriptors extends CSSStyleDeclaration {
	margin: string;
	marginTop: string;
	marginRight: string;
	marginBottom: string;
	marginLeft: string;
	marginBlock: string;
	marginBlockStart: string;
	marginBlockEnd: string;
	marginInline: string;
	marginInlineStart: string;
	marginInlineEnd: string;
	"margin-top": string;
	"margin-right": string;
	"margin-bottom": string;
	"margin-left": string;
	"margin-block": string;
	"margin-block-start": string;
	"margin-block-end": string;
	"margin-inline": string;
	"margin-inline-start": string;
	"margin-inline-end": string;
	inset: string;
	insetBlock: string;
	insetBlockStart: string;
	insetBlockEnd: string;
	insetInline: string;
	insetInlineStart: string;
	insetInlineEnd: string;
	top: string;
	left: string;
	right: string;
	bottom: string;
	"inset-block": string;
	"inset-block-start": string;
	"inset-block-end": string;
	"inset-inline": string;
	"inset-inline-start": string;
	"inset-inline-end": string;
	width: string;
	minWidth: string;
	maxWidth: string;
	height: string;
	minHeight: string;
	maxHeight: string;
	blockSize: string;
	minBlockSize: string;
	maxBlockSize: string;
	inlineSize: string;
	minInlineSize: string;
	maxInlineSize: string;
	"min-width": string;
	"max-width": string;
	"min-height": string;
	"max-height": string;
	"block-size": string;
	"min-block-size": string;
	"max-block-size": string;
	"inline-size": string;
	"min-inline-size": string;
	"max-inline-size": string;
	placeSelf: string;
	alignSelf: string;
	justifySelf: string;
	"place-self": string;
	"align-self": string;
	"justify-self": string;
	positionAnchor: string;
	"position-anchor": string;
	positionArea?: string;
	"position-area"?: string;
}

export interface CSSPositionTryDescriptorsConstructor extends Function {
	readonly prototype: CSSPositionTryDescriptors;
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

export interface CSSAnimation extends Animation {
	readonly animationName: string;
}

export interface CSSAnimationConstructor extends Function {
	readonly prototype: CSSAnimation;
}

export interface CSSLayerBlockRule extends CSSGroupingRule {
	readonly name: string;
}

export interface CSSLayerBlockRuleConstructor extends Function {
	readonly prototype: CSSLayerBlockRule;
}

export interface CSSLayerStatementRule extends CSSRule {
	readonly nameList: Iterable<string>;
}

export interface CSSLayerStatementRuleConstructor extends Function {
	readonly prototype: CSSLayerStatementRule;
}

export interface CSSScopeRule extends CSSGroupingRule {
	readonly start: string | null;
	readonly end: string | null;
}

export interface CSSScopeRuleConstructor extends Function {
	readonly prototype: CSSScopeRule;
}

export interface CSSConditionRule extends CSSGroupingRule {
	readonly conditionText: string;
}

export interface CSSConditionRuleConstructor extends Function {
	readonly prototype: CSSConditionRule;
}

export interface CSSMediaRule extends CSSConditionRule {
	readonly media: MediaList;
}

export interface CSSMediaRuleConstructor extends Function {
	readonly prototype: CSSMediaRule;
}

export interface CSSSupportsRule extends CSSConditionRule {

}

export interface CSSSupportsRuleConstructor extends Function {
	readonly prototype: CSSSupportsRule;
}

export interface CSSContainerRule extends CSSConditionRule {
	readonly containerName: string;
	readonly containerQuery: string;
	readonly conditions?: Iterable<CSSContainerCondition>;
}

export interface CSSContainerRuleConstructor extends Function {
	readonly prototype: CSSContainerRule;
}

export interface ContentVisibilityAutoStateChangeEvent extends Event {
	readonly skipped: boolean;
}

export interface ContentVisibilityAutoStateChangeEventConstructor extends Function {
	new (type: string, eventInitDict?: ContentVisibilityAutoStateChangeEventInit): ContentVisibilityAutoStateChangeEvent;
	readonly prototype: ContentVisibilityAutoStateChangeEvent;
}

export interface CSSCounterStyleRule extends CSSRule {
	name: string;
	system: string;
	symbols: string;
	additiveSymbols: string;
	negative: string;
	prefix: string;
	suffix: string;
	range: string;
	pad: string;
	speakAs: string;
	fallback: string;
}

export interface CSSCounterStyleRuleConstructor extends Function {
	readonly prototype: CSSCounterStyleRule;
}

export interface FontFace {
	family: string;
	style: string;
	weight: string;
	stretch: string;
	unicodeRange: string;
	featureSettings?: string;
	variationSettings?: string;
	display: string;
	ascentOverride?: string;
	descentOverride?: string;
	lineGapOverride?: string;
	readonly status: FontFaceLoadStatus;
	load(): Promise<FontFace>;
	readonly loaded: Promise<FontFace>;
}

export interface FontFaceConstructor extends Function {
	new (family: string, source: string | ArrayBuffer | ArrayBufferView, descriptors?: FontFaceDescriptors): FontFace;
	readonly prototype: FontFace;
}

export interface FontFaceSetLoadEvent extends Event {
	readonly fontfaces: Iterable<FontFace>;
}

export interface FontFaceSetLoadEventConstructor extends Function {
	new (type: string, eventInitDict?: FontFaceSetLoadEventInit): FontFaceSetLoadEvent;
	readonly prototype: FontFaceSetLoadEvent;
}

export interface FontFaceSet extends EventTarget {
	readonly size: number;
	has(value: FontFace): boolean;
	values?(): IterableIterator<FontFace>;
	add(value: FontFace): FontFaceSet;
	add(font: FontFace): FontFaceSet;
	delete(value: FontFace): boolean;
	delete(font: FontFace): boolean;
	clear(): void;
	clear(): void;
	onloading?: unknown;
	onloadingdone?: unknown;
	onloadingerror?: unknown;
	load(font: string, text?: string): Promise<Iterable<FontFace>>;
	check(font: string, text?: string): boolean;
	readonly ready: Promise<FontFaceSet>;
	readonly status: FontFaceSetLoadStatus;
}

export interface FontFaceSetConstructor extends Function {
	readonly prototype: FontFaceSet;
}

export interface CSSFontFeatureValuesRule extends CSSRule {
	fontFamily: string;
	readonly annotation?: CSSFontFeatureValuesMap;
	readonly ornaments?: CSSFontFeatureValuesMap;
	readonly stylistic?: CSSFontFeatureValuesMap;
	readonly swash?: CSSFontFeatureValuesMap;
	readonly characterVariant?: CSSFontFeatureValuesMap;
	readonly styleset?: CSSFontFeatureValuesMap;
}

export interface CSSFontFeatureValuesRuleConstructor extends Function {
	readonly prototype: CSSFontFeatureValuesRule;
}

export interface CSSFontFeatureValuesMap {
	readonly size: number;
	get(key: string): Iterable<number> | undefined;
	has(key: string): boolean;
	entries(): IterableIterator<[string, Iterable<number>]>;
	keys(): IterableIterator<string>;
	values(): IterableIterator<Iterable<number>>;
	set(key: string, value: Iterable<number>): CSSFontFeatureValuesMap;
	set(featureValueName: string, values: number | Iterable<number>): void;
	delete(key: string): boolean;
	clear(): void;
}

export interface CSSFontFeatureValuesMapConstructor extends Function {
	readonly prototype: CSSFontFeatureValuesMap;
}

export interface CSSFontPaletteValuesRule extends CSSRule {
	readonly name: string;
	readonly fontFamily: string;
	readonly basePalette: string;
	readonly overrideColors: string;
}

export interface CSSFontPaletteValuesRuleConstructor extends Function {
	readonly prototype: CSSFontPaletteValuesRule;
}

export interface CSSFontFaceDescriptors extends CSSStyleDeclaration {
	src: string;
	fontFamily: string;
	"font-family": string;
	fontStyle: string;
	"font-style": string;
	fontWeight: string;
	"font-weight": string;
	fontStretch: string;
	"font-stretch": string;
	fontWidth?: string;
	"font-width"?: string;
	sizeAdjust: string;
	"size-adjust": string;
	unicodeRange: string;
	"unicode-range": string;
	fontFeatureSettings: string;
	"font-feature-settings": string;
	fontVariationSettings?: string;
	"font-variation-settings"?: string;
	fontDisplay: string;
	"font-display": string;
	fontLanguageOverride?: string;
	"font-language-override"?: string;
	ascentOverride?: string;
	"ascent-override"?: string;
	descentOverride?: string;
	"descent-override"?: string;
	lineGapOverride?: string;
	"line-gap-override"?: string;
}

export interface CSSFontFaceDescriptorsConstructor extends Function {
	readonly prototype: CSSFontFaceDescriptors;
}

export interface CSSFontFaceRule extends CSSRule {
	readonly style: CSSStyleDeclaration;
}

export interface CSSFontFaceRuleConstructor extends Function {
	readonly prototype: CSSFontFaceRule;
}

