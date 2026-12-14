import { useEffect, useMemo, useState } from "react";
import { Megaphone, PhoneCall, Ticket } from "lucide-react";
import { toast } from "sonner";

import { canAccess, CONSULT_ROLES } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { ConsultationDialog } from "@/features/consultations/components/ConsultationDialog";
import { DoctorDutyToggle } from "@/features/doctors/components/DoctorDutyToggle";
import { useDoctors } from "@/features/doctors/hooks/useDoctors";
import { RecordIvDialog } from "@/features/iv/components/RecordIvDialog";
import { CallStaffDialog } from "@/features/notifications/components/CallStaffDialog";
import { useDoctorHandoffNotifications } from "@/features/notifications/hooks/useDoctorHandoffNotifications";
import { PrescriptionDialog } from "@/features/prescriptions/components/PrescriptionDialog";
import { useRequestPrint } from "@/features/print-requests/hooks/usePrintRequests";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { ApiError } from "@/shared/lib/api";
import { showForbiddenToast } from "@/shared/lib/forbiddenError";
import { DoctorQueueCards } from "./components/DoctorQueueCards";
import { DoctorQueueTable } from "./components/DoctorQueueTable";
import { QueueFilters } from "./components/QueueFilters";
import {
  useCallNextToken,
  useMarkTokenDone,
  useQueue,
  useRecallToken,
} from "./hooks/useQueue";
import { useQueueBusinessDate } from "./hooks/useQueueBusinessDate";
import type { VisitToken } from "./schemas/queueSchema";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function DoctorQueuePage() {
  const { user } = useAuth();
  const doctors = useDoctors();
  const [businessDate, setBusinessDate] = useQueueBusinessDate();
  const [doctorId, setDoctorId] = useState<number | null>(user?.doctorId ?? null);
  const [busyId, setBusyId] = useState<number | null>(null);
  const [calling, setCalling] = useState(false);
  const [consulting, setConsulting] = useState<VisitToken | null>(null);
  const [prescribing, setPrescribing] = useState<VisitToken | null>(null);
  const [recordingIv, setRecordingIv] = useState<VisitToken | null>(null);
  const [callingStaff, setCallingStaff] = useState(false);
  const isDoctor = user?.role === "doctor";
  const callNext = useCallNextToken();
  const recallToken = useRecallToken();
  const markDone = useMarkTokenDone();
  const sendPrescription = useRequestPrint();
  const notificationsEnabled = isDoctor && user?.doctorId != null;
  useDoctorHandoffNotifications(notificationsEnabled);
  const ownDoctor = isDoctor ? doctors.data?.find((doctor) => doctor.id === user?.doctorId) : undefined;

  useEffect(() => {
    if (isDoctor && user?.doctorId != null) setDoctorId(user.doctorId);
  }, [isDoctor, user?.doctorId]);

  const filter = useMemo(() => ({ businessDate, doctorId }), [businessDate, doctorId]);
  const queue = useQueue(filter, doctorId !== null);
  const inConsult = queue.data?.find((token) => token.status === "in_consult") ?? null;
  const canCallStaff =
    canAccess(user?.role, CONSULT_ROLES) && (user?.permissions.includes("consult") ?? false);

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

  function handleSendPrescription(token: VisitToken) {
    sendPrescription.mutate(
      { visitId: token.visitId, labOrderId: null, kind: "prescription" },
      {
        onSuccess: () => toast.success(`Prescription for ${token.patientName} sent to reception`),
        onError: (error) => toast.error(error.message),
      },
    );
  }

  function handleRecall(token: VisitToken) {
    setBusyId(token.id);
    recallToken.mutate(token.id, {
      onSuccess: (updated) => toast.success(`Recalled ${updated.tokenLabel}`),
      onError: (error) => toast.error(error.message),
      onSettled: () => setBusyId(null),
    });
  }

  function handleMarkDone(token: VisitToken) {
    setBusyId(token.id);
    markDone.mutate(token.id, {
      onSuccess: (updated) => toast.success(`${updated.tokenLabel} marked done`),
      onError: (error) => {
        if (error instanceof ApiError) showForbiddenToast(error, user?.username ?? "");
        else toast.error(error.message);
      },
      onSettled: () => setBusyId(null),
    });
  }

  return (
    <PageContainer max="wide">
      <PageHeader
        title="My queue"
        description="Call the next patient and close out consultations."
        action={
          <div className="flex items-center gap-2">
            {canCallStaff && (
              <Button size="sm" variant="outline" className="h-11 sm:h-8 sm:pointer-coarse:h-11" onClick={() => setCallingStaff(true)}>
                <Megaphone /> Call staff
              </Button>
            )}
            <Button
              size="sm"
              className="hidden sm:inline-flex"
              onClick={handleCallNext}
              disabled={doctorId === null || calling}
            >
              <PhoneCall /> {calling ? "Calling…" : "Call next"}
            </Button>
          </div>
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
          <div className="flex items-center justify-between gap-3">
            <p className="text-sm text-muted-foreground">{queue.data?.length ?? 0} tokens</p>
            <div className="flex items-center gap-2">
              {ownDoctor && (
                <DoctorDutyToggle doctorId={ownDoctor.id} onDuty={ownDoctor.onDuty} />
              )}
              <Button
                size="sm"
                className="h-11 sm:hidden"
                onClick={handleCallNext}
                disabled={doctorId === null || calling}
              >
                <PhoneCall /> {calling ? "Calling…" : "Call next"}
              </Button>
            </div>
          </div>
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
          <>
            <div className="hidden md:block">
              <DoctorQueueTable
                tokens={queue.data ?? []}
                role={user?.role}
                busyId={busyId}
                onRecall={handleRecall}
                onMarkDone={handleMarkDone}
                onRecordConsultation={setConsulting}
                onPrescribe={setPrescribing}
                onRecordIv={setRecordingIv}
                onSendPrescription={handleSendPrescription}
              />
            </div>
            <div className="md:hidden">
              <DoctorQueueCards
                tokens={queue.data ?? []}
                role={user?.role}
                busyId={busyId}
                onRecall={handleRecall}
                onMarkDone={handleMarkDone}
                onRecordConsultation={setConsulting}
                onPrescribe={setPrescribing}
                onRecordIv={setRecordingIv}
                onSendPrescription={handleSendPrescription}
              />
            </div>
          </>
        )}
      </Card>

      {consulting && (
        <ConsultationDialog
          visitId={consulting.visitId}
          patientName={consulting.patientName}
          doctorId={consulting.doctorId}
          tokenLabel={consulting.tokenLabel}
          open
          onOpenChange={(open) => {
            if (!open) setConsulting(null);
          }}
          onCompleted={() => {
            if (consulting) setPrescribing(consulting);
          }}
        />
      )}

      {prescribing && (
        <PrescriptionDialog
          key={prescribing.visitId}
          visitId={prescribing.visitId}
          patientName={prescribing.patientName}
          doctorId={prescribing.doctorId}
          open
          onOpenChange={(open) => {
            if (!open) setPrescribing(null);
          }}
        />
      )}

      {recordingIv && (
        <RecordIvDialog
          key={recordingIv.visitId}
          visitId={recordingIv.visitId}
          patientName={recordingIv.patientName}
          open
          onOpenChange={(open) => {
            if (!open) setRecordingIv(null);
          }}
        />
      )}
      <CallStaffDialog
        open={callingStaff}
        onOpenChange={setCallingStaff}
        visitId={consulting?.visitId ?? inConsult?.visitId ?? null}
      />
    </PageContainer>
  );
}
