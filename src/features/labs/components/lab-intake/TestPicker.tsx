import { useFormContext } from "react-hook-form";

import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useLabProfiles, useLabTests } from "../../hooks/useLabs";
import type { LabIntakeInput } from "../../schemas/labIntakeSchema";

/** Test/profile selection. Prices are intentionally never shown on this form. */
export function TestPicker() {
  const {
    watch,
    setValue,
    formState: { errors },
  } = useFormContext<LabIntakeInput>();
  const tests = useLabTests();
  const profiles = useLabProfiles();
  const testIds = watch("testIds");
  const profileIds = watch("profileIds");

  function toggle(field: "testIds" | "profileIds", id: number, selected: boolean) {
    const current = field === "testIds" ? testIds : profileIds;
    const next = selected ? [...current, id] : current.filter((value) => value !== id);
    setValue(field, next, { shouldDirty: true, shouldValidate: true });
  }

  return (
    <section className="space-y-4 rounded-xl border bg-card p-5 shadow-sm">
      <div className="border-b pb-3">
        <h2 className="text-lg font-semibold">Tests to perform</h2>
        <p className="text-sm text-muted-foreground">
          Pick individual tests, a profile, or both. Send the handoff after selection.
        </p>
      </div>
      {(tests.isPending || profiles.isPending) && (
        <div className="grid gap-2 sm:grid-cols-2">
          <Skeleton className="h-10" />
          <Skeleton className="h-10" />
          <Skeleton className="h-10" />
        </div>
      )}
      {profiles.data && profiles.data.length > 0 && (
        <div className="space-y-2">
          <p className="text-xs font-medium uppercase tracking-wider text-muted-foreground">Profiles</p>
          <div className="grid gap-2 sm:grid-cols-2">
            {profiles.data.map((profile) => (
              <Choice
                key={profile.id}
                id={`intake-profile-${profile.id}`}
                label={profile.name}
                checked={profileIds.includes(profile.id)}
                onCheckedChange={(checked) => toggle("profileIds", profile.id, checked)}
              />
            ))}
          </div>
        </div>
      )}
      <div className="space-y-2">
        <p className="text-xs font-medium uppercase tracking-wider text-muted-foreground">Tests</p>
        <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
          {tests.data?.map((test) => (
            <Choice
              key={test.id}
              id={`intake-test-${test.id}`}
              label={test.name}
              checked={testIds.includes(test.id)}
              onCheckedChange={(checked) => toggle("testIds", test.id, checked)}
            />
          ))}
        </div>
        {tests.data?.length === 0 && (
          <p className="text-sm text-muted-foreground">No active tests yet. Add them in Test Catalog.</p>
        )}
      </div>
      {errors.testIds && <p className="text-sm text-destructive">{errors.testIds.message}</p>}
    </section>
  );
}

function Choice({
  id,
  label,
  checked,
  onCheckedChange,
}: {
  id: string;
  label: string;
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
}) {
  return (
    <Label
      htmlFor={id}
      className="flex min-h-11 cursor-pointer items-center gap-3 rounded-lg border px-3 text-sm font-normal hover:bg-accent/50"
    >
      <Checkbox id={id} checked={checked} onCheckedChange={(value) => onCheckedChange(value === true)} />
      <span className="truncate">{label}</span>
    </Label>
  );
}
