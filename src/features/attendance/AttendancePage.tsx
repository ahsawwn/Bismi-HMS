import { useMemo, useState } from "react";
import { Link } from "react-router-dom";
import { QrCode, RotateCw, UserCheck } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { Button } from "@/shared/components/ui/button";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { AttendanceHistory } from "./components/AttendanceHistory";
import { attendanceColumns } from "./components/attendanceColumns";
import { OtpCodeDialog } from "./components/OtpCodeDialog";
import { OverrideRequestsCard } from "./components/qr/OverrideRequestsCard";
import { useQrSettings } from "./hooks/useQrAttendance";
import { otpAllowed } from "./schemas/qrAttendanceSchema";
import { ShiftWorkSection } from "./components/ShiftWorkSection";
import { useAttendanceRoster, useCreateShiftCloseOtp } from "./hooks/useAttendance";
import type { RosterRow, ShiftCloseOtp } from "./schemas/attendanceSchema";

const STATUS_FILTER = {
  columnId: "status",
  title: "Status",
  options: [
    { label: "On duty", value: "on-duty" },
    { label: "Checked out", value: "checked-out" },
    { label: "Not in", value: "absent" },
  ],
};

/**
 * `/attendance` (admin, reception): today's board, admins' pending override
 * requests, and (only as a fallback) reception OTPs. Staff check in and out
 * by scanning the attendance station at `/attendance-qr`.
 */
export default function AttendancePage() {
  const { user } = useAuth();
  const isAdmin = user?.role === "admin";
  const roster = useAttendanceRoster();
  const { mutate: issueOtp } = useCreateShiftCloseOtp();
  const qr = useQrSettings();
  const allowOtp = otpAllowed(qr.data);
  const [issued, setIssued] = useState<{ otp: ShiftCloseOtp; name: string } | null>(null);

  const columns = useMemo(
    () =>
      attendanceColumns(
        (row: RosterRow) =>
          issueOtp(row.userId, {
            onSuccess: (otp) => {
              setIssued({ otp, name: row.fullName });
              toast.success("Share this with the staff member — expires in 5 min.");
            },
            onError: (error) => toast.error(error.message),
          }),
        { currentUserId: user?.id ?? null, isAdmin, otpAllowed: allowOtp },
      ),
    [issueOtp, user?.id, isAdmin, allowOtp],
  );

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Attendance"
        description={
          qr.data?.enabled
            ? "Who is on duty today. Staff scan the attendance QR at reception to check in, pause, check out or close their shift."
            : "Who is on duty today. Staff need a code from here to check out or close their shift."
        }
        action={
          <div className="flex gap-2">
            {qr.data?.enabled && (
              <Button asChild size="sm">
                <Link to="/attendance-qr">
                  <QrCode /> Attendance screen
                </Link>
              </Button>
            )}
            <Button
              size="sm"
              variant="outline"
              onClick={() => roster.refetch()}
              disabled={roster.isFetching}
            >
              <RotateCw /> Refresh
            </Button>
          </div>
        }
      />
      {isAdmin && (
        <div className="mb-6">
          <OverrideRequestsCard />
        </div>
      )}
      {roster.isError ? (
        <p className="text-sm text-destructive">
          Could not load attendance: {roster.error.message}
        </p>
      ) : !roster.isPending && roster.data.length === 0 ? (
        <EmptyState
          icon={UserCheck}
          title="No staff accounts"
          description="Active user accounts appear here once they exist."
        />
      ) : (
        <DataTable
          columns={columns}
          data={roster.data ?? []}
          isLoading={roster.isPending}
          searchKey="fullName"
          searchPlaceholder="Search staff…"
          facetedFilters={[STATUS_FILTER]}
        />
      )}
      <div className="mt-8">
        <ShiftWorkSection isAdmin={isAdmin} />
      </div>
      {isAdmin && (
        <div className="mt-8">
          <AttendanceHistory />
        </div>
      )}
      <OtpCodeDialog
        otp={issued?.otp ?? null}
        staffName={issued?.name ?? ""}
        onOpenChange={(open) => !open && setIssued(null)}
      />
    </PageContainer>
  );
}
