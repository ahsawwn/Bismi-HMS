import { toast } from "sonner";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";

const OPD_REQUIRED = "vitals.opd_required";

/** Seeded off (migration 068): day-1 doctors must not be blocked on a
 * workflow nurses haven't been trained for yet. Turn on once nurses are
 * trained on the OPD vitals tab. */
export function OpdVitalsSettingsCard() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const data = settings.data;

  function toggle(checked: boolean) {
    update.mutate([{ key: OPD_REQUIRED, value: checked ? "true" : "false" }], {
      onSuccess: () => toast.success("OPD vitals setting saved"),
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>OPD vitals</CardTitle>
        <CardDescription>
          A doctor can always request vitals from the nurse or record them directly from the consult
          page. This only decides whether vitals are required before "Complete consult" is allowed.
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-2">
        {settings.isPending && <Skeleton className="h-12" />}
        {settings.isError && <p className="text-sm text-destructive">{settings.error.message}</p>}
        {data && (
          <Label className="flex items-start gap-2 text-sm font-normal">
            <Checkbox
              className="mt-0.5"
              checked={data[OPD_REQUIRED] === "true"}
              disabled={update.isPending}
              onCheckedChange={(checked) => toggle(checked === true)}
            />
            <span>
              Require vitals before completing OPD consultations
              <span className="block text-xs text-muted-foreground">
                Recommended: turn on after nurses are trained on the OPD vitals tab.
              </span>
            </span>
          </Label>
        )}
      </CardContent>
    </Card>
  );
}
