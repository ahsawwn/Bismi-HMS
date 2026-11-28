import { useState } from "react";
import { FlaskConical, Layers3 } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { LabProfileDialog } from "@/features/labs/components/LabProfileDialog";
import { LabTestDialog } from "@/features/labs/components/LabTestDialog";
import { labProfileColumns, labTestColumns } from "@/features/labs/components/lab-columns";
import { useLabProfiles, useLabTests } from "@/features/labs/hooks/useLabs";
import type { LabProfile, LabTest } from "@/features/labs/schemas/labSchema";

export function LabSettingsTab() {
  const tests = useLabTests();
  const profiles = useLabProfiles();
  const [editingTest, setEditingTest] = useState<LabTest | null>(null);
  const [editingProfile, setEditingProfile] = useState<LabProfile | null>(null);

  return (
    <div className="space-y-4">
      <Card>
        <CardHeader>
          <CardTitle>Test catalog</CardTitle>
          <CardDescription>Reference ranges, formulas and pricing stay in the existing lab editor.</CardDescription>
        </CardHeader>
        <CardContent className="flex justify-end">
          <LabTestDialog />
        </CardContent>
      </Card>
      <DataTable
        columns={labTestColumns(true, setEditingTest, true)}
        data={tests.data ?? []}
        isLoading={tests.isPending}
        searchKey="name"
        searchPlaceholder="Search tests…"
      />

      <Card>
        <CardHeader>
          <CardTitle>Profiles</CardTitle>
          <CardDescription>Group tests into reusable panels.</CardDescription>
        </CardHeader>
        <CardContent className="flex justify-end">
          <LabProfileDialog />
        </CardContent>
      </Card>
      <DataTable
        columns={labProfileColumns(true, setEditingProfile, true)}
        data={profiles.data ?? []}
        isLoading={profiles.isPending}
        searchKey="name"
        searchPlaceholder="Search profiles…"
      />

      <Card>
        <CardHeader>
          <CardTitle>External labs</CardTitle>
          <CardDescription>
            <FlaskConical className="mr-1 inline size-3.5" aria-hidden="true" />
            Dispatch configuration arrives with the external-lab workflow.
          </CardDescription>
        </CardHeader>
        <CardContent className="flex items-center gap-2 text-sm text-muted-foreground">
          <Layers3 className="size-4" aria-hidden="true" /> In-house tests continue to work unchanged.
        </CardContent>
      </Card>

      {editingTest && (
        <LabTestDialog
          key={editingTest.id}
          test={editingTest}
          open
          onOpenChange={(next) => { if (!next) setEditingTest(null); }}
        />
      )}
      {editingProfile && (
        <LabProfileDialog
          key={editingProfile.id}
          profile={editingProfile}
          open
          onOpenChange={(next) => { if (!next) setEditingProfile(null); }}
        />
      )}
    </div>
  );
}
