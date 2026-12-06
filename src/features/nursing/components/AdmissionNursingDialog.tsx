import { Activity, NotebookPen } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { useAdmissionNotes, useAdmissionVitals } from "../hooks/useNursing";
import { NursingNotesList } from "./NursingNotesList";
import { VitalsChart } from "./VitalsChart";
import { VitalsTimeline } from "./VitalsTimeline";

interface AdmissionNursingDialogProps {
  admission: { id: number; patientName: string; wardName: string; bedNumber: string };
  onClose: () => void;
}

/** Read-only nursing record for one stay: vitals and nursing notes from the ward phone. */
export function AdmissionNursingDialog({ admission, onClose }: AdmissionNursingDialogProps) {
  const vitals = useAdmissionVitals(admission.id);
  const notes = useAdmissionNotes(admission.id);

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent size="complex">
        <DialogHeader>
          <DialogTitle>Nursing record · {admission.patientName}</DialogTitle>
          <DialogDescription>
            {admission.wardName} · bed {admission.bedNumber}. Recorded by the ward nurse on the phone app.
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <Tabs defaultValue="vitals">
            <TabsList>
              <TabsTrigger value="vitals">Vitals{vitals.data ? ` (${vitals.data.length})` : ""}</TabsTrigger>
              <TabsTrigger value="notes">Nursing notes{notes.data ? ` (${notes.data.length})` : ""}</TabsTrigger>
            </TabsList>
            <TabsContent value="vitals" className="space-y-4">
              {vitals.isPending ? (
                <Skeleton className="h-40 w-full" />
              ) : vitals.isError ? (
                <p className="text-sm text-destructive">{vitals.error.message}</p>
              ) : vitals.data.length === 0 ? (
                <EmptyState icon={Activity} title="No vitals yet" description="The ward nurse records vitals from the phone app." />
              ) : (
                <>
                  {vitals.data.length > 5 && <VitalsChart vitals={vitals.data} />}
                  <VitalsTimeline vitals={vitals.data} />
                </>
              )}
            </TabsContent>
            <TabsContent value="notes">
              {notes.isPending ? (
                <Skeleton className="h-40 w-full" />
              ) : notes.isError ? (
                <p className="text-sm text-destructive">{notes.error.message}</p>
              ) : notes.data.length === 0 ? (
                <EmptyState icon={NotebookPen} title="No nursing notes" description="Notes are added on the phone and cannot be edited." />
              ) : (
                <NursingNotesList notes={notes.data} />
              )}
            </TabsContent>
          </Tabs>
        </DialogBody>
      </DialogContent>
    </Dialog>
  );
}
