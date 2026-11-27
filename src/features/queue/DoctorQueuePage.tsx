import { useEffect, useMemo, useState } from "react";
import { format } from "date-fns";
import { PhoneCall, Ticket } from "lucide-react";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { ConsultationDialog } from "@/features/consultations/components/ConsultationDialog";
import { useDoctors } from "@/features/doctors/hooks/useDoctors";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { DoctorQueueTable } from "./components/DoctorQueueTable";
import { QueueFilters } from "./components/QueueFilters";
import { useCallNextToken, useQueue, useSetTokenStatus } from "./hooks/useQueue";
import type { VisitToken } from "./schemas/queueSchema";

export default function DoctorQueuePage() {
  const { user } = useAuth();
  const doctors = useDoctors();
  const [businessDate, setBusinessDate] = useState(() => format(new Date(), "yyyy-MM-dd"));
  const [doctorId, setDoctorId] = useState<number | null>(user?.doctorId ?? null);
  const [busyId, setBusyId] = useState<number | null>(null);
  const [calling, setCalling] = useState(false);
  const [consulting, setConsulting] = useState<VisitToken | null>(null);
  const isDoctor = user?.role === "doctor";
  const callNext = useCallNextToken();
  const setStatus = useSetTokenStatus();

  useEffect(() => {
    if (isDoctor && user?.doctorId != null) setDoctorId(user.doctorId);
  }, [isDoctor, user?.doctorId]);

  const filter = useMemo(() => ({ businessDate, doctorId }), [businessDate, doctorId]);
  const queue = useQueue(filter, doctorId !== null);

  function handleCallNext() {
    if (doctorId === null) return;
    setCalling(true);
    callNext.mutate(
      { doctorId, businessDate },
      {
        onSuccess: (token) => {
          if (token) toast.success(`Calling ${token.tokenLabel} — ${token.patientName}`);
          else toast.info("No waiting tokens for this doctor");
        },
        onError: (error) => toast.error(error.message),
        onSettled: () => setCalling(false),
      },
    );
  }

  function handleMarkDone(token: VisitToken) {
    setBusyId(token.id);
    setStatus.mutate(
      { id: token.id, status: "done" },
      {
        onSuccess: (updated) => toast.success(`${updated.tokenLabel} marked done`),
        onError: (error) => toast.error(error.message),
        onSettled: () => setBusyId(null),
      },
    );
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="My queue"
        description="Call the next patient and close out consultations."
        action={
          <Button size="sm" onClick={handleCallNext} disabled={doctorId === null || calling}>
            <PhoneCall /> {calling ? "Calling…" : "Call next"}
          </Button>
        }
      />

      <Card>
        <CardContent className="space-y-4 pt-5">
          <QueueFilters
            businessDate={businessDate}
            doctorId={doctorId ?? null}
            doctors={doctors.data ?? []}
            onBusinessDateChange={setBusinessDate}
            onDoctorChange={setDoctorId}
            doctorLabel={isDoctor ? "Assigned doctor" : "Doctor"}
            disableDoctor={isDoctor}
          />
          <p className="text-sm text-muted-foreground">{queue.data?.length ?? 0} tokens</p>
        </CardContent>
      </Card>

      <Card className="overflow-hidden p-0">
        {doctorId === null ? (
          <EmptyState
            icon={Ticket}
            title="Select a doctor"
            description="Choose a doctor to view their queue."
            className="m-5"
          />
        ) : queue.isError ? (
          <EmptyState
            icon={Ticket}
            title="Could not load the queue"
            description={queue.error.message}
            className="m-5"
          />
        ) : queue.isPending ? (
          <p className="p-6 text-sm text-muted-foreground">Loading queue…</p>
        ) : (
          <DoctorQueueTable
            tokens={queue.data ?? []}
            busyId={busyId}
            onMarkDone={handleMarkDone}
            onRecordConsultation={setConsulting}
          />
        )}
      </Card>

      {consulting && (
        <ConsultationDialog
          visitId={consulting.visitId}
          patientName={consulting.patientName}
          doctorId={consulting.doctorId}
          open
          onOpenChange={(open) => {
            if (!open) setConsulting(null);
          }}
        />
      )}
    </div>
  );
}
