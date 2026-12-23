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
