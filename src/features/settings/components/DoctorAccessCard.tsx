import { toast } from "sonner";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";

const KEY = "clinical.doctors_see_all_patients";

/** Whether doctors read every patient's record or only patients they treated. */
export function DoctorAccessCard() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const allPatients = settings.data?.[KEY] !== "false";

  function save(checked: boolean) {
    update.mutate([{ key: KEY, value: checked ? "true" : "false" }], {
      onSuccess: () => toast.success("Doctor access saved"),
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Doctor access to patient records</CardTitle>
        <CardDescription>
          On: doctors can look up any patient and read every visit, prescription, lab result and IV
          order, so they see treatment by colleagues. Off: only patients they treated. Doctors never
          edit another doctor&apos;s visit, and never see money.
        </CardDescription>
      </CardHeader>
      <CardContent>
        {settings.isPending && <Skeleton className="h-6" />}
        {settings.isError && <p className="text-sm text-destructive">{settings.error.message}</p>}
        {settings.data && (
          <Label className="flex items-center gap-2 text-sm font-normal">
            <Checkbox
              checked={allPatients}
              disabled={update.isPending}
              onCheckedChange={(checked) => save(checked === true)}
            />
            Doctors can read every patient&apos;s record
          </Label>
        )}
      </CardContent>
    </Card>
  );
}
