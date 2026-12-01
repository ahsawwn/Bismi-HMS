import { hasCapability } from "@/features/auth/lib/permissions";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { useRecentPatients } from "@/features/patients/hooks/usePatients";
import { CommandEmpty, CommandGroup, CommandItem } from "@/shared/components/ui/command";

/** Patients this user opened or registered today, shown before typing. */
export function RecentPatientsGroup({ onSelect }: { onSelect: (id: number) => void }) {
  const { user } = useAuth();
  const recent = useRecentPatients(true, hasCapability(user, "clinical_read"));
  if (!recent.data?.length) {
    return <CommandEmpty>Type at least 2 characters to search.</CommandEmpty>;
  }
  return (
    <CommandGroup heading="Recent patients">
      {recent.data.map((patient) => (
        <CommandItem
          key={patient.id}
          value={`recent-${patient.id}`}
          onSelect={() => onSelect(patient.id)}
        >
          <span className="min-w-0 flex-1 truncate font-medium">{patient.name}</span>
          <span className="tabular shrink-0 text-xs text-muted-foreground">
            {patient.cnic ?? patient.phone}
          </span>
        </CommandItem>
      ))}
    </CommandGroup>
  );
}
