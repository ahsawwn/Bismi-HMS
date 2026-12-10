import { toast } from "sonner";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";

const OPTIONS = [
  { key: "prescription.show_vitals", label: "Print this visit's vitals (when a nurse recorded them)" },
  { key: "prescription.show_advised_tests", label: "Print \"Investigations advised\" (tests ordered on the visit)" },
] as const;

/** What the printed prescription adds beyond the doctor's own notes. */
export function PrescriptionPrintCard() {
  const settings = useSettings();
  const update = useUpdateSettings();

  function save(key: string, checked: boolean) {
    update.mutate([{ key, value: checked ? "true" : "false" }], {
      onSuccess: () => toast.success("Prescription printing saved"),
      onError: (error) => toast.error(error.message),
    });
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Prescription printing</CardTitle>
        <CardDescription>
          A section prints only when there is something to show: a visit without vitals or lab
          orders prints exactly as before. Only this visit&apos;s vitals are used.
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-3">
        {settings.isPending && <Skeleton className="h-12" />}
        {settings.isError && <p className="text-sm text-destructive">{settings.error.message}</p>}
        {settings.data &&
          OPTIONS.map(({ key, label }) => (
            <Label key={key} className="flex items-center gap-2 text-sm font-normal">
              <Checkbox
                checked={settings.data[key] !== "false"}
                disabled={update.isPending}
                onCheckedChange={(checked) => save(key, checked === true)}
              />
              {label}
            </Label>
          ))}
      </CardContent>
    </Card>
  );
}
