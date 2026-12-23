import type { CreateLabProfileInput, LabProfile, UpdateLabProfileInput } from "../schemas/labSchema";

export const emptyProfileForm: UpdateLabProfileInput = {
  name: "",
  code: null,
  description: null,
  category: null,
  sampleType: null,
  pricePaise: 0,
  testIds: [],
  active: true,
};

export function profileToForm(profile: LabProfile): UpdateLabProfileInput {
  return {
    name: profile.name,
    code: profile.code ?? null,
    description: profile.description,
    category: profile.category,
    sampleType: profile.sampleType,
    pricePaise: profile.pricePaise ?? 0,
    testIds: profile.testIds,
    active: profile.active,
  };
}

/** Seeds a new profile's form from an existing one, as a starting point to edit before saving. */
export function duplicateProfileForm(profile: LabProfile): UpdateLabProfileInput {
  return {
    name: `${profile.name} (Copy)`,
    code: null,
    description: profile.description,
    category: profile.category,
    sampleType: profile.sampleType,
    pricePaise: profile.pricePaise ?? 0,
    testIds: profile.testIds,
    active: true,
  };
}

const trimOrNull = (value: string | null | undefined) => value?.trim() || null;

/** Non-admins never send a price; the backend also ignores one from them. */
export function formToProfilePayload(
  values: UpdateLabProfileInput,
  canSetPrice: boolean,
): CreateLabProfileInput {
  return {
    name: values.name.trim(),
    code: trimOrNull(values.code)?.toUpperCase() ?? null,
    description: trimOrNull(values.description),
    category: trimOrNull(values.category),
    sampleType: trimOrNull(values.sampleType),
    pricePaise: canSetPrice ? values.pricePaise : 0,
    testIds: values.testIds,
  };
}

/** Savings of a bundle price against the sum of its tests, as paise and whole percent. */
export function bundleSavings(sumPaise: number, pricePaise: number) {
  const saved = sumPaise - pricePaise;
  const percent = sumPaise > 0 ? Math.round((saved / sumPaise) * 100) : 0;
  return { saved, percent };
}

/** 80% of the tests' sum, rounded to the nearest rupee — a starting point
 *  the admin can always override before saving. */
export function suggestBundlePrice(testsSumPaise: number): number {
  return Math.round((testsSumPaise * 0.8) / 100) * 100;
}
