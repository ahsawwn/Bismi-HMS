import { CircleCheck, CircleSlash } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { useSetDoctorDuty } from "../hooks/useDoctors";

interface DoctorDutyToggleProps {
  doctorId: number;
  onDuty: boolean;
}

/** Lets a signed-in doctor open or close their own availability for assignments. */
export function DoctorDutyToggle({ doctorId, onDuty }: DoctorDutyToggleProps) {
  const setDuty = useSetDoctorDuty();

  return (
    <Button
      size="sm"
      className="h-11 sm:h-8 sm:pointer-coarse:h-11"
      variant={onDuty ? "default" : "outline"}
      disabled={setDuty.isPending}
      onClick={() =>
        setDuty.mutate(
          { id: doctorId, onDuty: !onDuty },
          {
            onSuccess: () =>
              toast.success(onDuty ? "You are now off duty" : "You are on duty — reception can assign you"),
            onError: (error) => toast.error(error.message),
          },
        )
      }
    >
      {onDuty ? <CircleCheck /> : <CircleSlash />}
      {onDuty ? "On duty" : "Go on duty"}
    </Button>
  );
}
