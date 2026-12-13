import { CircleCheck, CircleSlash } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import { useSetDoctorDuty } from "../hooks/useDoctors";

interface DoctorDutyToggleProps {
  doctorId: number;
  onDuty: boolean;
}

const OFF_DUTY_REASONS = ["Lunch", "Break", "Meeting", "Home visit", "Other"];

/**
 * Lets a signed-in doctor open or close their own availability for
 * assignments. Going off duty asks for a reason (shown to reception in the
 * doctor picker); going back on duty is one tap. Going on duty needs today's
 * attendance check-in — the backend refuses it otherwise.
 */
export function DoctorDutyToggle({ doctorId, onDuty }: DoctorDutyToggleProps) {
  const setDuty = useSetDoctorDuty();

  function setOffDuty(reason: string) {
    setDuty.mutate(
      { id: doctorId, onDuty: false, reason },
      {
        onSuccess: () => toast.success(`You are now off duty · ${reason}`),
        onError: (error) => toast.error(error.message),
      },
    );
  }

  if (onDuty) {
    return (
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button size="sm" className="h-11 sm:h-8 sm:pointer-coarse:h-11" disabled={setDuty.isPending}>
            <CircleCheck /> On duty
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          {OFF_DUTY_REASONS.map((reason) => (
            <DropdownMenuItem key={reason} onSelect={() => setOffDuty(reason)}>
              Going off duty · {reason}
            </DropdownMenuItem>
          ))}
        </DropdownMenuContent>
      </DropdownMenu>
    );
  }

  return (
    <Button
      size="sm"
      className="h-11 sm:h-8 sm:pointer-coarse:h-11"
      variant="outline"
      disabled={setDuty.isPending}
      onClick={() =>
        setDuty.mutate(
          { id: doctorId, onDuty: true },
          {
            onSuccess: () => toast.success("You are on duty — reception can assign you"),
            onError: (error) => toast.error(error.message),
          },
        )
      }
    >
      <CircleSlash /> Go on duty
    </Button>
  );
}
