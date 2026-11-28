import { useState } from "react";
import { ChevronsUpDown, Plus, Search, UserRound } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/shared/components/ui/popover";
import { useCreatePatient, useSearchPatients } from "@/features/patients/hooks/usePatients";
import { WALK_IN_REASON, type Patient } from "@/features/patients/schemas/patientSchema";

export function PatientPicker({
  value,
  onChange,
}: {
  value: Patient | null;
  onChange: (patient: Patient | null) => void;
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [creating, setCreating] = useState(false);
  const [name, setName] = useState("");
  const [phone, setPhone] = useState("");
  const [cnic, setCnic] = useState("");
  const [noCnic, setNoCnic] = useState(false);
  const matches = useSearchPatients(query);
  const createPatient = useCreatePatient();

  function select(patient: Patient) {
    onChange(patient);
    setOpen(false);
    setQuery("");
  }

  function quickCreate() {
    createPatient.mutate(
      {
        name: name.trim(),
        phone: phone.trim() || null,
        altPhone: null,
        cnic: noCnic ? null : cnic.trim() || null,
        cnicReason: noCnic ? WALK_IN_REASON : null,
        gender: null,
        dateOfBirth: null,
        ageYears: null,
        address: null,
        bloodGroup: null,
        allergies: null,
        chronicConditions: null,
        notes: null,
      },
      {
        onSuccess: (patient) => {
          toast.success(patient.phone ? "Patient added" : "Patient registered");
          select(patient);
          setCreating(false);
          setName("");
          setPhone("");
          setCnic("");
          setNoCnic(false);
        },
        onError: (error) => toast.error(error.message),
      }
    );
  }

  return (
    <div className="space-y-2">
      <Popover open={open} onOpenChange={setOpen}>
        <PopoverTrigger asChild>
          <Button
            type="button"
            variant="outline"
            role="combobox"
            aria-expanded={open}
            className="w-full justify-between font-normal"
          >
            {value ? value.name : "Search or register a patient"}
            <ChevronsUpDown className="ml-2 h-4 w-4 shrink-0 opacity-50" />
          </Button>
        </PopoverTrigger>
        <PopoverContent className="w-[var(--radix-popover-trigger-width)] p-0">
          <div className="flex items-center gap-2 border-b px-3 py-2">
            <Search className="h-4 w-4 shrink-0 text-muted-foreground" />
            <Input
              autoFocus
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder="Name or phone…"
              className="h-8 border-0 p-0 shadow-none focus-visible:ring-0"
            />
          </div>
          <div className="max-h-64 overflow-y-auto p-1">
            {query.trim().length < 2 ? (
              <p className="px-2 py-4 text-center text-xs text-muted-foreground">
                Type at least 2 characters to search
              </p>
            ) : matches.isPending ? (
              <p className="px-2 py-4 text-center text-xs text-muted-foreground">
                Searching…
              </p>
            ) : (matches.data?.length ?? 0) === 0 ? (
              <p className="px-2 py-4 text-center text-xs text-muted-foreground">
                No matching patients
              </p>
            ) : (
              matches.data?.map((patient) => (
                <button
                  key={patient.id}
                  type="button"
                  onClick={() => select(patient)}
                  className="flex w-full items-center gap-2 rounded-sm px-2 py-2 text-left text-sm hover:bg-accent"
                >
                  <UserRound className="h-4 w-4 shrink-0 text-muted-foreground" />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate font-medium">{patient.name}</span>
                    {patient.phone && (
                      <span className="block text-xs text-muted-foreground">
                        {patient.phone}
                      </span>
                    )}
                  </span>
                </button>
              ))
            )}
          </div>
          <div className="border-t p-2">
            <Button
              type="button"
              variant="ghost"
              size="sm"
              className="w-full justify-start"
              onClick={() => {
                setCreating(true);
                setOpen(false);
              }}
            >
              <Plus /> Register new patient
            </Button>
          </div>
        </PopoverContent>
      </Popover>

      <Dialog open={creating} onOpenChange={setCreating}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Register patient</DialogTitle>
            <DialogDescription>
              Add a patient and link them to this visit. A phone number can only belong to one patient.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-4">
            <div className="space-y-2">
              <Label htmlFor="picker-patient-name">Name</Label>
              <Input
                id="picker-patient-name"
                autoFocus
                value={name}
                onChange={(event) => setName(event.target.value)}
                placeholder="e.g. Ayesha Khan"
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="picker-patient-phone">Phone (optional)</Label>
              <Input
                id="picker-patient-phone"
                inputMode="tel"
                value={phone}
                onChange={(event) => setPhone(event.target.value)}
                placeholder="0300-1234567"
              />
            </div>
            <div className="flex items-center gap-2">
              <Checkbox
                id="picker-no-cnic"
                checked={noCnic}
                onCheckedChange={(checked) => setNoCnic(checked === true)}
              />
              <Label htmlFor="picker-no-cnic">No CNIC available (walk-in)</Label>
            </div>
            {!noCnic && (
              <div className="space-y-2">
                <Label htmlFor="picker-patient-cnic">CNIC</Label>
                <Input
                  id="picker-patient-cnic"
                  inputMode="numeric"
                  value={cnic}
                  onChange={(event) => setCnic(event.target.value)}
                  placeholder="12345-1234567-1"
                />
              </div>
            )}
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => setCreating(false)}>
              Cancel
            </Button>
            <Button
              type="button"
              disabled={
                name.trim().length < 1 ||
                (!noCnic && !/^\d{5}-\d{7}-\d$/.test(cnic.trim())) ||
                createPatient.isPending
              }
              onClick={quickCreate}
            >
              {createPatient.isPending ? "Saving…" : "Register & select"}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
