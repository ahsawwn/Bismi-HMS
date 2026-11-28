import { useState } from "react";
import { FormProvider, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Link } from "react-router-dom";
import { CircleCheck } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useCreateLabIntake } from "../../hooks/useLabs";
import {
  labIntakeSchema,
  type LabIntakeInput,
  type LabIntakeResult,
} from "../../schemas/labIntakeSchema";
import { PatientFields } from "./PatientFields";
import { TestPicker } from "./TestPicker";

const DEFAULTS: LabIntakeInput = {
  patient: {
    name: "",
    phone: null,
    altPhone: null,
    cnic: null,
    cnicReason: null,
    gender: null,
    dateOfBirth: null,
    ageYears: null,
    address: null,
    bloodGroup: null,
    allergies: null,
    chronicConditions: null,
    notes: null,
  },
  testIds: [],
  profileIds: [],
  notes: null,
};

export function LabIntakeForm() {
  const [sent, setSent] = useState<LabIntakeResult | null>(null);
  const create = useCreateLabIntake();
  const form = useForm<LabIntakeInput>({
    resolver: zodResolver(labIntakeSchema),
    defaultValues: DEFAULTS,
    mode: "onBlur",
  });

  const submit = form.handleSubmit(
    (values) =>
      create.mutate(values, {
        onSuccess: (result) => {
          setSent(result);
          form.reset(DEFAULTS);
          toast.success("Patient registered and sent to reception for billing");
        },
        onError: (error) => toast.error(error.message),
      }),
    () => toast.error("Check the highlighted fields and select at least one test"),
  );

  return (
    <FormProvider {...form}>
      <form onSubmit={submit} className="space-y-5">
        {sent && (
          <Card className="border-primary/30 bg-primary/5">
            <CardContent className="flex flex-wrap items-center gap-3 pt-6">
              <CircleCheck className="size-5 text-primary" aria-hidden="true" />
              <div className="min-w-0 flex-1">
                <p className="font-medium">Sent to reception</p>
                <p className="text-sm text-muted-foreground">
                  Visit #{sent.visitId} · order #{sent.labOrderId} is ready for billing.
                </p>
              </div>
              <Button asChild size="sm" variant="outline">
                <Link to={`/visits/${sent.visitId}`}>Open visit</Link>
              </Button>
            </CardContent>
          </Card>
        )}
        <PatientFields />
        <TestPicker />
        <section className="space-y-2 rounded-xl border bg-card p-5 shadow-sm">
          <Label htmlFor="intake-notes">Lab notes (optional)</Label>
          <Textarea
            id="intake-notes"
            rows={3}
            placeholder="Sample notes, priority, or instructions for the lab team"
            {...form.register("notes")}
          />
        </section>
        <div className="flex justify-end">
          <Button type="submit" size="lg" loading={create.isPending} className="w-full sm:w-auto">
            Register patient & send to reception
          </Button>
        </div>
      </form>
    </FormProvider>
  );
}
