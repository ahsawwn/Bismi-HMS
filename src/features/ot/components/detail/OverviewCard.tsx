import { useRef } from "react";
import { FileImage, Upload } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { uploadConsentScan } from "../../api/otApi";
import { useConsentScan } from "../../hooks/useOt";
import { useOtAccess } from "../../hooks/useOtAccess";
import { useSurgeryMutation } from "../../hooks/useOtMutations";
import { drName, localStamp, timeRange, titleCase } from "../../lib/ot";
import type { Surgery } from "../../schemas/otSchema";

function Row({ label, value }: { label: string; value: string | null | undefined }) {
  return (
    <div className="grid grid-cols-[9rem_1fr] gap-2 text-sm">
      <dt className="text-muted-foreground">{label}</dt>
      <dd className="whitespace-pre-wrap">{value || "—"}</dd>
    </div>
  );
}

const readFile = (file: File) =>
  new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result));
    reader.onerror = () => reject(new Error("The image could not be read"));
    reader.readAsDataURL(file);
  });

/** Overview and pre-op, including the signed consent scan. */
export function OverviewCard({ surgery }: { surgery: Surgery }) {
  const access = useOtAccess();
  const input = useRef<HTMLInputElement>(null);
  const scan = useConsentScan(surgery.id, surgery.hasConsentScan);
  const upload = useSurgeryMutation(
    async (file: File) => uploadConsentScan(surgery.id, file.type, await readFile(file)),
    "Consent scan uploaded",
  );
  const canUpload = access.canSchedule && !surgery.surgeonSignatureAt && surgery.status !== "cancelled";

  return (
    <Card>
      <CardHeader><CardTitle className="text-base">Overview and pre-op</CardTitle></CardHeader>
      <CardContent className="space-y-4">
        <dl className="space-y-1.5">
          <Row label="Patient" value={`${surgery.patientName}${surgery.tokenLabel ? ` · ${surgery.tokenLabel}` : ""}`} />
          <Row label="Ward / bed" value={surgery.wardBed ?? "Day-care (not admitted)"} />
          <Row label="When" value={`${surgery.scheduledDate} · ${timeRange(surgery)} (${surgery.scheduledDurationMinutes} min)`} />
          <Row label="OT room" value={surgery.otRoomName} />
          <Row label="Surgeon" value={drName(surgery.primarySurgeonName)} />
          <Row label="Assistant" value={drName(surgery.assistantSurgeonName)} />
          <Row label="Anesthetist" value={surgery.anesthetistName ? drName(surgery.anesthetistName) : "No anesthetist assigned"} />
          <Row label="Anesthesia" value={titleCase(surgery.anesthesiaType)} />
          <Row label="Scrub / circulating" value={[surgery.scrubNurseName, surgery.circulatingNurseName].map((n) => n ?? "—").join(" / ")} />
          <Row label="Diagnosis" value={surgery.diagnosis} />
          <Row label="Fitness" value={titleCase(surgery.fitnessStatus)} />
          <Row label="Consent" value={surgery.consentConfirmed ? "Signed consent confirmed" : "Not confirmed"} />
          <Row label="Pre-op notes" value={surgery.preOpNotes} />
          {surgery.startedAt && <Row label="Started" value={localStamp(surgery.startedAt)} />}
          {surgery.endedAt && <Row label="Ended" value={`${localStamp(surgery.endedAt)} (${surgery.actualDurationMinutes ?? "—"} min)`} />}
          {surgery.postponeCount > 0 && <Row label="Postponed" value={`${surgery.postponeCount}× — ${surgery.statusReason ?? ""}`} />}
        </dl>
        <div className="space-y-2">
          <p className="flex items-center gap-2 text-sm font-medium"><FileImage className="size-4" /> Signed consent scan</p>
          {scan.data && (
            <a href={`data:${scan.data.mime};base64,${scan.data.data}`} target="_blank" rel="noreferrer">
              <img src={`data:${scan.data.mime};base64,${scan.data.data}`} alt="Signed consent"
                className="max-h-48 rounded-md border object-contain" />
            </a>
          )}
          {scan.data && <p className="text-xs text-muted-foreground">Uploaded {localStamp(scan.data.uploadedAt)} by {scan.data.uploadedByName}</p>}
          {!surgery.hasConsentScan && <p className="text-sm text-muted-foreground">No scan uploaded.</p>}
          {canUpload && (
            <>
              <input ref={input} type="file" accept="image/jpeg,image/png,image/webp" hidden
                onChange={(event) => { const file = event.target.files?.[0]; if (file) upload.mutate(file); event.target.value = ""; }} />
              <Button size="sm" variant="outline" loading={upload.isPending} onClick={() => input.current?.click()}>
                <Upload /> {surgery.hasConsentScan ? "Replace scan" : "Upload scan"}
              </Button>
            </>
          )}
        </div>
      </CardContent>
    </Card>
  );
}
