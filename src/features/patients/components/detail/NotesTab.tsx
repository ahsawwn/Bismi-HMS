import { useState } from "react";
import { toast } from "sonner";

import { hasCapability } from "@/features/auth/lib/permissions";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Button } from "@/shared/components/ui/button";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useUpdatePatient } from "../../hooks/usePatients";
import { fieldsFromForm, formFromPatient } from "../../schemas/patientFormSchema";
import type { Patient } from "../../schemas/patientSchema";

/** Notes about the person, not about one visit. The desk edits, others read. */
export function NotesTab({ patient }: { patient: Patient }) {
  const { user } = useAuth();
  const update = useUpdatePatient();
  const [draft, setDraft] = useState<string | null>(null);
  const notes = draft ?? patient.notes ?? "";

  if (!hasCapability(user, "desk")) {
    return <p className="text-sm whitespace-pre-wrap">{patient.notes ?? "No notes."}</p>;
  }
  function save() {
    update.mutate(
      { id: patient.id, input: { ...fieldsFromForm(formFromPatient(patient), false), notes: notes.trim() || null } },
      {
        onSuccess: () => {
          setDraft(null);
          toast.success("Notes saved");
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }
  return (
    <div className="flex max-w-2xl flex-col gap-1.5">
      <Label htmlFor="patient-page-notes">Patient notes</Label>
      <Textarea
        id="patient-page-notes"
        rows={8}
        className="min-h-48 max-h-96"
        maxLength={1000}
        value={notes}
        placeholder="Anything worth knowing at the next visit."
        onChange={(event) => setDraft(event.target.value)}
      />
      <div className="flex justify-end gap-2 pt-1">
        {draft !== null && (
          <Button type="button" size="sm" variant="outline" onClick={() => setDraft(null)}>
            Discard
          </Button>
        )}
        <Button
          type="button"
          size="sm"
          loading={update.isPending}
          disabled={draft === null || draft === (patient.notes ?? "")}
          onClick={save}
        >
          Save notes
        </Button>
      </div>
    </div>
  );
}
