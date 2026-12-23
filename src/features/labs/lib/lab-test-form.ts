import type {
  CreateLabTestInput,
  LabReferenceRange,
  LabTest,
  UpdateLabTestInput,
} from "../schemas/labSchema";

export const emptyTestForm: UpdateLabTestInput = {
  name: "",
  category: null,
  sampleType: null,
  pricePaise: 0,
  referenceRange: null,
  unit: null,
  code: null,
  formula: null,
  resultType: "numeric",
  visibility: "all",
  isExternal: false,
  ranges: [],
  active: true,
};

export function testToForm(test: LabTest): UpdateLabTestInput {
  return {
    name: test.name,
    category: test.category,
    sampleType: test.sampleType,
    pricePaise: test.pricePaise ?? 0,
    referenceRange: test.referenceRange,
    unit: test.unit,
    code: test.code,
    formula: test.formula,
    resultType: test.resultType,
    visibility: test.visibility,
    isExternal: test.isExternal,
    ranges: test.ranges.map(({ id: _id, labTestId: _t, sortOrder: _s, ...range }) => range),
    active: test.active,
  };
}

/** Seeds a new test's form from an existing one: `_COPY` code, same ranges,
 *  price reset to 0 (admin sets a fresh price) so nothing is billed twice. */
export function duplicateTestForm(test: LabTest): UpdateLabTestInput {
  return { ...testToForm(test), code: test.code ? `${test.code}_COPY` : null, pricePaise: 0 };
}

/** Words that abbreviate to a fixed code fragment when they appear after the
 *  first significant word (e.g. "Neutrophil Percentage" -> NEUT_PCT). */
const CODE_WORD_ABBREVIATIONS: Record<string, string> = {
  percentage: "PCT", percent: "PCT", count: "CNT", absolute: "ABS", ratio: "RATIO",
  volume: "VOL", width: "WIDTH", concentration: "CONC", index: "IDX", total: "TOT",
  direct: "DIR", indirect: "IND", free: "FREE", antigen: "AG", antibody: "AB",
};
/** Dropped when leading: they describe the sample, not the analyte. */
const CODE_STOPWORDS = new Set(["serum", "plasma", "urine", "blood", "test", "level"]);

/** Best-effort code from a test name; always editable before saving. */
export function suggestCode(name: string): string {
  const words = name.trim().split(/\s+/).filter(Boolean);
  while (words.length > 1 && CODE_STOPWORDS.has(words[0].toLowerCase())) words.shift();
  if (words.length === 0) return "";
  const [first, ...rest] = words;
  const head = first.toUpperCase().slice(0, 4);
  const tail = rest
    .map((word) => CODE_WORD_ABBREVIATIONS[word.toLowerCase()] ?? word.toUpperCase().slice(0, 3))
    .filter(Boolean);
  return [head, ...tail].join("_");
}

/** Keyword -> category, checked against the test name; falls back to the
 *  last category used in this browser (sticky), set by the caller. */
const CATEGORY_KEYWORDS: [RegExp, string][] = [
  [/urin/i, "Urine"],
  [/stool|occult/i, "Pathology"],
  [/culture|sensitivity|c&s|swab/i, "Microbiology"],
  [/hbsag|hcv|hiv|vdrl|widal|typhidot|rheumatoid|crp|asot/i, "Serology"],
  [/neutrophil|lymphocyte|monocyte|eosinophil|basophil|haemoglobin|hemoglobin|hgb|platelet|rbc|wbc|esr|reticulocyte/i, "Hematology"],
  [/serum|plasma|glucose|urea|creatinine|bilirubin|electrolyte|enzyme|lipid|cholesterol|protein/i, "Biochemistry"],
];

export function suggestCategory(name: string): string | null {
  const match = CATEGORY_KEYWORDS.find(([pattern]) => pattern.test(name));
  return match?.[1] ?? null;
}

const STICKY_CATEGORY_KEY = "lab-test-dialog:last-category";

export function rememberCategory(category: string | null) {
  if (category) window.localStorage.setItem(STICKY_CATEGORY_KEY, category);
}

export function lastUsedCategory(): string | null {
  return window.localStorage.getItem(STICKY_CATEGORY_KEY);
}

/** Numeric/positive-negative hints from common naming patterns; defaults to text. */
export function suggestResultType(name: string): UpdateLabTestInput["resultType"] {
  if (/screen|antigen test|rapid test|detected|hbsag|hcv ab|hiv ab|vdrl|pregnancy/i.test(name)) return "positive_negative";
  if (/count|percentage|percent|ratio|level|concentration|index|volume|width|rate|time\b/i.test(name)) return "numeric";
  return "text";
}

/** A small, explicitly limited dictionary of well-known adult reference
 *  ranges, keyed by lower-cased test name. Never guessed for a name not
 *  listed here (DO-NOT: don't invent ranges for unknown tests). */
const KNOWN_REFERENCE_RANGES: Record<string, string> = {
  "serum ferritin": "20 - 250 ng/mL (adult)",
  "haemoglobin": "13 - 17 g/dL (male), 12 - 15.5 g/dL (female)",
  "hemoglobin": "13 - 17 g/dL (male), 12 - 15.5 g/dL (female)",
  "fasting blood sugar": "70 - 100 mg/dL",
  "random blood sugar": "70 - 140 mg/dL",
  "serum creatinine": "0.6 - 1.3 mg/dL",
  "blood urea": "15 - 45 mg/dL",
  "serum uric acid": "3.5 - 7.2 mg/dL",
  "total cholesterol": "< 200 mg/dL (desirable)",
  "serum calcium": "8.5 - 10.5 mg/dL",
  "tsh": "0.4 - 4.0 mIU/L",
  "vitamin d": "30 - 100 ng/mL",
  "vitamin b12": "200 - 900 pg/mL",
};

export function suggestReferenceRange(name: string): string | null {
  return KNOWN_REFERENCE_RANGES[name.trim().toLowerCase()] ?? null;
}

const trimOrNull = (value: string | null | undefined) => value?.trim() || null;

/** Normalises form values into the payload the backend expects. */
export function formToPayload(
  values: UpdateLabTestInput,
  calculated: boolean,
  canSetPrice: boolean,
): CreateLabTestInput {
  return {
    name: values.name.trim(),
    category: trimOrNull(values.category),
    sampleType: trimOrNull(values.sampleType),
    pricePaise: canSetPrice ? values.pricePaise : 0,
    referenceRange: trimOrNull(values.referenceRange),
    unit: trimOrNull(values.unit),
    code: trimOrNull(values.code)?.toUpperCase() ?? null,
    formula: calculated && values.resultType === "numeric" ? trimOrNull(values.formula) : null,
    resultType: values.resultType,
    visibility: values.visibility,
    isExternal: values.isExternal,
    ranges: values.ranges,
  };
}

/** Mirrors `lab_formula::parse_dependencies`: unique `{{CODE}}` tokens, uppercased. */
export function parseDependencies(formula: string | null | undefined): string[] {
  if (!formula) return [];
  const found = new Set<string>();
  for (const match of formula.matchAll(/\{\{\s*([A-Za-z0-9_-]+)\s*\}\}/g)) {
    found.add(match[1].toUpperCase());
  }
  return [...found];
}

const blankRange: LabReferenceRange = {
  gender: null,
  ageMinMonths: null,
  ageMaxMonths: null,
  minValue: null,
  maxValue: null,
  textRange: null,
  unit: null,
  notes: null,
  criticalLow: null,
  criticalHigh: null,
};

export const RANGE_PRESETS: { label: string; range: LabReferenceRange }[] = [
  { label: "Adult male", range: { ...blankRange, gender: "male", ageMinMonths: 216 } },
  { label: "Adult female", range: { ...blankRange, gender: "female", ageMinMonths: 216 } },
  { label: "Child (0-12y)", range: { ...blankRange, ageMinMonths: 0, ageMaxMonths: 144 } },
  { label: "Neonate", range: { ...blankRange, ageMinMonths: 0, ageMaxMonths: 1 } },
];

/** Full update payload for one test with some fields changed. */
export function testUpdatePayload(
  test: LabTest,
  patch: Partial<UpdateLabTestInput>,
  canSetPrice: boolean,
): UpdateLabTestInput {
  const values = { ...testToForm(test), ...patch };
  return { ...formToPayload(values, Boolean(values.formula), canSetPrice), active: values.active };
}

/** Client-side formula check: known codes, not itself, arithmetic only, balanced brackets. */
export function checkFormula(
  formula: string | null | undefined,
  knownCodes: Set<string>,
  ownCode: string | null | undefined,
): string | null {
  const text = formula?.trim() ?? "";
  if (!text) return "Enter a formula";
  const deps = parseDependencies(text);
  if (deps.length === 0) return "Reference at least one test as {{CODE}}";
  const self = ownCode?.trim().toUpperCase();
  for (const dep of deps) {
    if (dep === self) return "A formula cannot reference its own test";
    if (!knownCodes.has(dep)) return `Unknown dependency: ${dep}`;
  }
  const bare = text.replace(/\{\{\s*[A-Za-z0-9_-]+\s*\}\}/g, "1");
  if (!/^[\d.\s+\-*/()]+$/.test(bare)) return "Only numbers, + − × ÷ and brackets are allowed";
  let depth = 0;
  for (const char of bare) {
    depth += char === "(" ? 1 : char === ")" ? -1 : 0;
    if (depth < 0) return "Brackets do not match";
  }
  return depth === 0 ? null : "Brackets do not match";
}

export const newRange = (): LabReferenceRange => ({ ...blankRange });

export const monthsToYears = (months: number | null) =>
  months === null ? "" : String(Math.round((months / 12) * 10) / 10);

export const yearsToMonths = (raw: string): number | null =>
  raw.trim() === "" || Number.isNaN(Number(raw)) ? null : Math.max(0, Math.round(Number(raw) * 12));

export const numberOrNull = (raw: string): number | null =>
  raw.trim() === "" || Number.isNaN(Number(raw)) ? null : Number(raw);
