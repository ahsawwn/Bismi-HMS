import type { FinanceFormValues } from "../schemas/financeSchema";
import type { SettingsMap } from "../schemas/settingsSchema";

export const FINANCE_DEFAULTS: FinanceFormValues = {
  raastEnabled: false,
  raastMerchantId: "",
  raastMerchantName: "",
  raastMerchantCity: "",
  raastMcc: "8062",
  jazzcashEnabled: false,
  jazzcashNumber: "",
  easypaisaEnabled: false,
  easypaisaNumber: "",
  requireReference: true,
};

const KEYS: Record<keyof FinanceFormValues, string> = {
  raastMerchantId: "raast.merchant_id",
  raastMerchantName: "raast.merchant_name",
  raastMerchantCity: "raast.merchant_city",
  raastMcc: "raast.mcc",
  raastEnabled: "raast.enabled",
  jazzcashEnabled: "payment.jazzcash_enabled",
  jazzcashNumber: "payment.jazzcash_number",
  easypaisaEnabled: "payment.easypaisa_enabled",
  easypaisaNumber: "payment.easypaisa_number",
  requireReference: "payments.require_reference_for_non_cash",
};

export function financeFromSettings(settings: SettingsMap): FinanceFormValues {
  const entries = Object.entries(FINANCE_DEFAULTS).map(([name, fallback]) => {
    const saved = settings[KEYS[name as keyof FinanceFormValues]];
    if (saved === undefined) return [name, fallback];
    return [name, typeof fallback === "boolean" ? saved.toLowerCase() === "true" : saved];
  });
  return Object.fromEntries(entries) as FinanceFormValues;
}

/**
 * Entries are saved one by one and the server wants a complete merchant while
 * Raast is on: switching off goes first, switching on goes last.
 */
export function financeChanges(settings: SettingsMap, values: FinanceFormValues) {
  const changes = (Object.keys(KEYS) as Array<keyof FinanceFormValues>)
    .map((name) => ({ key: KEYS[name], value: String(values[name]) }))
    .filter(({ key, value }) => (settings[key] ?? "") !== value);
  const isSwitch = ({ key }: { key: string }) => key === KEYS.raastEnabled;
  const rest = changes.filter((change) => !isSwitch(change));
  const toggle = changes.filter(isSwitch);
  return values.raastEnabled ? [...rest, ...toggle] : [...toggle, ...rest];
}
