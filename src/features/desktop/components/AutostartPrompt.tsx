import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
  AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { useDesktopPrefs, useDismissAutostartPrompt, useSetAutostart } from "../hooks/useDesktopPrefs";

/** Asked once per PC, to an admin, until auto-start has been switched on or declined. */
export function AutostartPrompt() {
  const { user, mustChangePassword } = useAuth();
  const prefs = useDesktopPrefs();
  const enable = useSetAutostart();
  const dismiss = useDismissAutostartPrompt();
  const busy = enable.isPending || dismiss.isPending;
  const open =
    user?.role === "admin" && prefs.data != null && !prefs.data.autostartConfigured && !mustChangePassword;

  return (
    <AlertDialog open={open}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Start Bismi automatically?</AlertDialogTitle>
          <AlertDialogDescription>
            Bismi will start in the system tray when Windows starts, so the server is up for phones
            and reception browsers without anyone logging in. You can change this in Settings → General.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel disabled={busy} onClick={() => dismiss.mutate(undefined)}>
            Not now
          </AlertDialogCancel>
          <AlertDialogAction disabled={busy} onClick={() => enable.mutate(true)}>
            Enable auto-start
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
