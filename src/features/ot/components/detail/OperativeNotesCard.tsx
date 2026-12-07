import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { completeSurgery, saveOperativeNotes } from "../../api/otApi";
import { useOtAccess } from "../../hooks/useOtAccess";
import { useSurgeryMutation } from "../../hooks/useOtMutations";
import { notesFormSchema, type NotesForm } from "../../schemas/otForms";
import type { Surgery } from "../../schemas/otSchema";

const INTRA: [keyof NotesForm, string][] = [
  ["intraOpFindings", "Findings"],
  ["procedurePerformed", "Procedure performed (required to complete)"],
  ["complications", "Complications"],
];
const POST: [keyof NotesForm, string][] = [
  ["postOpPlan", "Instructions / medication summary"],
  ["postOpDiet", "Diet"],
  ["postOpMobility", "Mobility"],
  ["postOpDrains", "Drains"],
  ["postOpFollowUp", "Follow-up"],
];

const values = (s: Surgery): NotesForm => ({
  intraOpFindings: s.intraOpFindings ?? "", procedurePerformed: s.procedurePerformed ?? "", complications: s.complications ?? "",
  estimatedBloodLossMl: s.estimatedBloodLossMl, postOpPlan: s.postOpPlan ?? "", postOpDiet: s.postOpDiet ?? "",
  postOpMobility: s.postOpMobility ?? "", postOpDrains: s.postOpDrains ?? "", postOpFollowUp: s.postOpFollowUp ?? "",
});

/** Intra-op record and post-op plan. Saving keeps the status; Complete needs the sign-out phase. */
export function OperativeNotesCard({ surgery }: { surgery: Surgery }) {
  const access = useOtAccess();
  const form = useForm<NotesForm>({ resolver: zodResolver(notesFormSchema), values: values(surgery), resetOptions: { keepDirtyValues: true } });
  const save = useSurgeryMutation((input: NotesForm) => saveOperativeNotes(surgery.id, input), "Operative notes saved");
  const complete = useSurgeryMutation((input: NotesForm) => completeSurgery(surgery.id, input), "Surgery completed");
  const editable = access.canOperate && !surgery.surgeonSignatureAt && ["in_progress", "completed"].includes(surgery.status);
  const started = ["in_progress", "completed"].includes(surgery.status);
  const field = ([name, label]: [keyof NotesForm, string]) => (
    <div key={name} className="grid gap-1.5">
      <Label htmlFor={`notes-${name}`}>{label}</Label>
      <Textarea id={`notes-${name}`} rows={2} readOnly={!editable} {...form.register(name)} />
    </div>
  );

  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-base">Intra-op record and post-op plan</CardTitle>
        <CardDescription>
          {started ? "Written by the surgeon. Sign from the actions bar once the surgery is complete." : "Opens once the surgery has started."}
        </CardDescription>
      </CardHeader>
      {started && (
        <form onSubmit={form.handleSubmit((input) => save.mutate(input, { onSuccess: () => form.reset(input) }))}>
          <CardContent className="grid gap-4 lg:grid-cols-2">
            <FormErrorBanner mutation={[save, complete]} className="lg:col-span-2" />
            <div className="space-y-3">
              {INTRA.map(field)}
              <div className="grid gap-1.5">
                <Label htmlFor="notes-ebl">Estimated blood loss (ml)</Label>
                <Input id="notes-ebl" type="number" min={0} className="tabular" readOnly={!editable}
                  {...form.register("estimatedBloodLossMl", { setValueAs: (v) => (v === "" || v == null ? null : Number(v)) })} />
              </div>
            </div>
            <div className="space-y-3">{POST.map(field)}</div>
          </CardContent>
          {editable && (
            <CardFooter className="justify-end gap-2">
              <Button type="submit" variant="outline" loading={save.isPending}>Save notes</Button>
              {surgery.status === "in_progress" && (
                <Button type="button" loading={complete.isPending} disabled={!surgery.signoutDone}
                  title={surgery.signoutDone ? undefined : "Complete the sign-out phase first"}
                  onClick={form.handleSubmit((input) => complete.mutate(input))}>
                  Complete Surgery
                </Button>
              )}
            </CardFooter>
          )}
        </form>
      )}
    </Card>
  );
}
