import { useFormContext } from "react-hook-form";

import { useLabProfiles, useLabTests } from "../../hooks/useLabs";
import type { LabIntakeInput } from "../../schemas/labIntakeSchema";
import { LabTestBrowser } from "../test-browser/LabTestBrowser";
import { SelectionChips } from "../test-browser/SelectionChips";
import { useTestSelection } from "../test-browser/useTestSelection";

/** Test/profile selection. Prices are intentionally never shown on this form. */
export function TestPicker() {
  const {
    watch,
    setValue,
    formState: { errors },
  } = useFormContext<LabIntakeInput>();
  const tests = useLabTests();
  const profiles = useLabProfiles();
  const selection = useTestSelection(
    tests.data,
    profiles.data,
    { testIds: watch("testIds"), profileIds: watch("profileIds") },
    (next) => {
      setValue("profileIds", next.profileIds, { shouldDirty: true, shouldValidate: true });
      setValue("testIds", next.testIds, { shouldDirty: true, shouldValidate: true });
    },
  );

  return (
    <section className="space-y-4 rounded-xl border bg-card p-5 shadow-sm">
      <div className="border-b pb-3">
        <h2 className="text-lg font-semibold">Tests to perform</h2>
        <p className="text-sm text-muted-foreground">
          Search or browse by category; add single tests, whole profiles, or both. Send the handoff after selection.
        </p>
      </div>
      <LabTestBrowser
        tests={tests.data}
        profiles={profiles.data}
        loading={tests.isPending || profiles.isPending}
        selection={selection}
        showPrices={false}
        listClassName="max-h-[50vh]"
      />
      <SelectionChips tests={tests.data} profiles={profiles.data} selection={selection} showPrices={false} />
      {errors.testIds && <p className="text-sm text-destructive">{errors.testIds.message}</p>}
    </section>
  );
}
