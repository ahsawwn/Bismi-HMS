import { useState } from "react";
import { Navigate, useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { BismiDefaultsStep } from "@/features/setup/components/BismiDefaultsStep";
import { SeedCredentialsScreen } from "@/features/setup/components/SeedCredentialsScreen";
import { useSeedBismiDefaults, useSeedStatus } from "@/features/setup/hooks/useSeed";
import type { SeedSummary } from "@/features/setup/schemas/seedSchema";
import { AuthShell } from "./components/AuthShell";
import { SetupAdminForm } from "./components/SetupAdminForm";
import { useAuthStatus, useSetupAdmin } from "./hooks/useAuth";

type Stage = "admin" | "defaults" | "credentials";

const COPY: Record<Stage, { title: string; description: string }> = {
  admin: {
    title: "Set up Bismi Complex Hospital",
    description: "Step 1 of 2 — create the first administrator account.",
  },
  defaults: {
    title: "Load your hospital's data?",
    description:
      "Step 2 of 2 — this creates the actual staff, doctors, wards, and beds for Bismi Complex Hospital. You can edit any of it later in Settings.",
  },
  credentials: {
    title: "Staff accounts are ready",
    description: "Hand each person their own sign-in slip.",
  },
};

export default function SetupPage() {
  const auth = useAuthStatus();
  const navigate = useNavigate();
  const setup = useSetupAdmin();
  const seed = useSeedBismiDefaults();
  const [stage, setStage] = useState<Stage>("admin");
  const [summary, setSummary] = useState<SeedSummary | null>(null);
  const seedStatus = useSeedStatus(stage === "defaults");

  if (auth.isPending) {
    return <div className="flex min-h-screen items-center justify-center text-sm text-muted-foreground">Loading…</div>;
  }
  if (auth.isError || !auth.data) {
    return <div className="flex min-h-screen items-center justify-center text-sm text-destructive">{auth.error?.message ?? "Unable to load setup status"}</div>;
  }
  // Once this page created the admin, hasUsers turns true mid-wizard: stay here.
  if (auth.data.hasUsers && setup.isIdle) return <Navigate to="/login" replace />;

  const finish = () => navigate("/", { replace: true });
  const loadDefaults = () =>
    seed.mutate(undefined, {
      onSuccess: (result) => {
        setSummary(result);
        setStage("credentials");
      },
    });

  const { title, description } = COPY[stage];
  return (
    <AuthShell title={title} description={description} wide={stage !== "admin"}>
      {stage === "admin" && (
        <SetupAdminForm
          pending={setup.isPending}
          onSubmit={(values) =>
            setup.mutate(
              { username: values.username, fullName: values.fullName, password: values.password },
              {
                onSuccess: () => {
                  toast.success("Administrator account created");
                  setStage("defaults");
                },
                onError: (error) => toast.error(error.message),
              },
            )
          }
        />
      )}
      {stage === "defaults" && (
        <BismiDefaultsStep
          status={seedStatus.data}
          loading={seedStatus.isPending}
          seeding={seed.isPending}
          error={seed.error ?? seedStatus.error}
          onLoad={loadDefaults}
          onSkip={finish}
        />
      )}
      {stage === "credentials" && summary && <SeedCredentialsScreen summary={summary} onContinue={finish} />}
    </AuthShell>
  );
}
