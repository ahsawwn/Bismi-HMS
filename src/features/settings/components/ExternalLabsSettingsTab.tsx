import { ExternalCostsCard } from "@/features/vials/components/ExternalCostsCard";
import { VialTypesCard } from "@/features/vials/components/VialTypesCard";

/** Tube types and what the external (referral) lab charges per test. */
export function ExternalLabsSettingsTab() {
  return (
    <div className="space-y-6">
      <VialTypesCard />
      <ExternalCostsCard />
    </div>
  );
}
