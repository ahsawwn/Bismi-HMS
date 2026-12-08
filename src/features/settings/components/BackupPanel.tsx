import { useState } from "react";
import { format } from "date-fns";
import { DatabaseBackup, Upload } from "lucide-react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { toast } from "sonner";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { useBackupDatabase, useRestoreDatabase } from "../hooks/useSettings";
import { RequirePermission } from "@/features/permissions/components/RequirePermission";

const filters = [{ name: "SQLite database", extensions: ["db"] }];

export function BackupPanel() {
  const backup = useBackupDatabase();
  const restore = useRestoreDatabase();
  const [restoreSource, setRestoreSource] = useState<string | null>(null);

  async function handleBackup() {
    const destination = await save({
      defaultPath: `bismi_backup_${format(new Date(), "yyyyMMdd_HHmmss")}.db`,
      filters,
    });
    if (!destination) return;
    backup.mutate(destination, {
      onSuccess: (path) => toast.success(`Backup saved: ${path}`),
      onError: (error) => toast.error(error.message),
    });
  }

  async function handlePickRestore() {
    const picked = await open({ multiple: false, directory: false, filters });
    if (typeof picked === "string") setRestoreSource(picked);
  }

  function handleRestore() {
    if (!restoreSource) return;
    const source = restoreSource;
    restore.mutate(source, {
      onSuccess: (result) => {
        setRestoreSource(null);
        toast.success(
          `Database restored. A safety copy was kept at ${result.safetyBackup}`,
          { duration: 10000 }
        );
      },
      onError: (error) => {
        setRestoreSource(null);
        toast.error(error.message);
      },
    });
  }

  return (
    <div className="space-y-4">
      <Card>
        <CardHeader>
          <CardTitle>Backup</CardTitle>
          <CardDescription>
            Creates a consistent copy with SQLite VACUUM INTO. Choose a destination; the filename
            stays timestamp-only.
          </CardDescription>
        </CardHeader>
        <CardContent>
          <RequirePermission permission="backup_restore" action="back up the database">
            <Button onClick={() => void handleBackup()} loading={backup.isPending}>
              <DatabaseBackup /> {backup.isPending ? "Creating…" : "Create backup"}
            </Button>
          </RequirePermission>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Restore</CardTitle>
          <CardDescription>
            Restoring replaces all current data. A timestamped safety backup is always taken first
            and the selected file is integrity-checked before it is used.
          </CardDescription>
        </CardHeader>
        <CardContent>
          <RequirePermission permission="backup_restore" action="restore the database">
            <Button variant="outline" onClick={() => void handlePickRestore()} loading={restore.isPending}>
              <Upload /> Choose backup file
            </Button>
          </RequirePermission>
        </CardContent>
      </Card>

      <AlertDialog open={Boolean(restoreSource)} onOpenChange={(next) => !next && setRestoreSource(null)}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Restore this backup?</AlertDialogTitle>
            <AlertDialogDescription>
              This replaces the live database. A safety backup will be created automatically before
              the restore, and the app will reload the restored settings.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel disabled={restore.isPending}>Cancel</AlertDialogCancel>
            <AlertDialogAction
              variant="destructive"
              disabled={restore.isPending}
              onClick={(event) => {
                event.preventDefault();
                handleRestore();
              }}
            >
              {restore.isPending ? "Restoring…" : "Restore database"}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}
