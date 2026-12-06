import { useNavigate } from "react-router-dom";
import { LogOut, Smartphone } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Button } from "@/shared/components/ui/button";
import { useLogout } from "../hooks/useAuth";

/** Shown instead of the app to roles that only work on the staff phone app. */
export function PhoneOnlyNotice() {
  const logout = useLogout();
  const navigate = useNavigate();
  return (
    <div className="flex min-h-screen items-center justify-center p-6">
      <EmptyState
        icon={Smartphone}
        title="Use the Bismi Staff phone app"
        description="Nurse accounts work on the phone app: ward beds, vitals, IV status and nursing notes. There are no nurse screens on the desktop."
        className="max-w-md"
        action={
          <Button
            variant="outline"
            disabled={logout.isPending}
            onClick={() =>
              logout.mutate(undefined, {
                onSuccess: () => navigate("/login", { replace: true }),
                onError: (error) => toast.error(error.message),
              })
            }
          >
            <LogOut /> Sign out
          </Button>
        }
      />
    </div>
  );
}
