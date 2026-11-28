import type { Doctor } from "@/features/doctors/schemas/doctorSchema";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";

interface QueueFiltersProps {
  businessDate: string;
  doctorId: number | null;
  doctors: Doctor[];
  onBusinessDateChange: (businessDate: string) => void;
  onDoctorChange: (doctorId: number | null) => void;
  doctorLabel?: string;
  disableDoctor?: boolean;
  hideDoctor?: boolean;
}

export function QueueFilters({
  businessDate,
  doctorId,
  doctors,
  onBusinessDateChange,
  onDoctorChange,
  doctorLabel = "Doctor",
  disableDoctor = false,
  hideDoctor = false,
}: QueueFiltersProps) {
  return (
    <div className="flex flex-col gap-4 sm:flex-row sm:items-end">
      <div className="space-y-2 sm:w-48">
        <Label htmlFor="queue-business-date">Business date</Label>
        <Input
          id="queue-business-date"
          type="date"
          value={businessDate}
          onChange={(event) => {
            if (event.target.value) onBusinessDateChange(event.target.value);
          }}
        />
      </div>
      {!hideDoctor && <div className="space-y-2 sm:w-64">
        <Label htmlFor="queue-doctor-filter">{doctorLabel}</Label>
        <Select
          value={doctorId === null ? "all" : String(doctorId)}
          onValueChange={(value) => onDoctorChange(value === "all" ? null : Number(value))}
          disabled={disableDoctor}
        >
          <SelectTrigger id="queue-doctor-filter" className="w-full">
            <SelectValue placeholder="All doctors" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="all">All doctors</SelectItem>
            {doctors.map((doctor) => (
              <SelectItem key={doctor.id} value={String(doctor.id)}>
                {doctor.name}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>}
    </div>
  );
}
