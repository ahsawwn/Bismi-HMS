import { useState } from "react";
import { format } from "date-fns";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { useOnDutyDoctors } from "@/features/doctors/hooks/useDoctors";
import { useVisits } from "@/features/visits/hooks/useVisits";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/shared/components/ui/dialog";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useIssueToken } from "../hooks/useQueue";

interface IssueTokenDialogProps {
  businessDate: string;
  defaultDoctorId?: number | null;
}

export function IssueTokenDialog({ businessDate, defaultDoctorId = null }: IssueTokenDialogProps) {
  const [open, setOpen] = useState(false);
  const [visitId, setVisitId] = useState<number | null>(null);
  const [doctorId, setDoctorId] = useState<number | null>(defaultDoctorId);
  const visits = useVisits();
  const doctors = useOnDutyDoctors();
  const issue = useIssueToken();

  const openVisits = (visits.data ?? []).filter((visit) => visit.status === "open");
  const assignableDoctors = doctors.data ?? [];

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      setVisitId(null);
      setDoctorId(defaultDoctorId);
      issue.reset();
    }
  }

  function handleSubmit() {
    if (visitId === null || doctorId === null) {
      toast.error("Select a visit and a doctor");
      return;
    }
    issue.mutate(
      { visitId, doctorId, businessDate },
      {
        onSuccess: (token) => {
          toast.success(`Token ${token.tokenLabel} issued`);
          handleOpenChange(false);
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger asChild>
        <Button size="sm" disabled={!visits.isPending && openVisits.length === 0}>
          <Plus /> Assign doctor &amp; token
        </Button>
      </DialogTrigger>
      <DialogContent size="sm">
        <DialogHeader>
          <DialogTitle>Issue a queue token</DialogTitle>
          <DialogDescription>
            Token for {businessDate}. Assign a visit to a doctor who is on duty now.
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <div className="space-y-4">
            <div className="space-y-2">
              <Label htmlFor="queue-visit">Visit</Label>
              <Select
                value={visitId === null ? "" : String(visitId)}
                onValueChange={(value) => {
                  const selected = openVisits.find((visit) => visit.id === Number(value));
                  setVisitId(selected?.id ?? null);
                  if (selected?.doctorId != null) setDoctorId(selected.doctorId);
                }}
              >
                <SelectTrigger id="queue-visit" className="w-full">
                  <SelectValue placeholder={visits.isPending ? "Loading visits…" : "Select an open visit"} />
                </SelectTrigger>
                <SelectContent>
                  {openVisits.map((visit) => (
                    <SelectItem key={visit.id} value={String(visit.id)}>
                      {visit.patientName} · {format(new Date(visit.createdAt), "dd MMM, h:mm a")}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              {!visits.isPending && openVisits.length === 0 && (
                <p className="text-xs text-muted-foreground">No open visits are available.</p>
              )}
            </div>
            <div className="space-y-2">
              <Label htmlFor="queue-issue-doctor">Doctor</Label>
              <Select
                value={doctorId === null ? "" : String(doctorId)}
                onValueChange={(value) => setDoctorId(Number(value))}
              >
                <SelectTrigger id="queue-issue-doctor" className="w-full">
                  <SelectValue placeholder="Select a doctor" />
                </SelectTrigger>
                <SelectContent>
                  {assignableDoctors.map((doctor) => (
                    <SelectItem key={doctor.id} value={String(doctor.id)}>
                      {doctor.name}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              {!doctors.isPending && assignableDoctors.length === 0 && (
                <p className="text-xs text-muted-foreground">
                  No doctor is on duty. Ask a doctor to switch on duty in the app.
                </p>
              )}
            </div>
          </div>
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={() => handleOpenChange(false)}>
            Cancel
          </Button>
          <Button type="button" onClick={handleSubmit} loading={issue.isPending}>
            {issue.isPending ? "Issuing…" : "Issue token"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
