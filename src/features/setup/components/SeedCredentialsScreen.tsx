import { Copy, Download, Printer } from "lucide-react";
import { toast } from "sonner";

import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { Button } from "@/shared/components/ui/button";
import {
  Table, TableBody, TableCell, TableHead, TableHeader, TableRow,
} from "@/shared/components/ui/table";
import { copyText } from "@/shared/lib/clipboard";
import { credentialsText, downloadCredentials, printCredentials, CREDENTIALS_FILENAME } from "../lib/credentials";
import type { SeedSummary } from "../schemas/seedSchema";

interface SeedCredentialsScreenProps {
  summary: SeedSummary;
  onContinue: () => void;
}

/** Shown once, right after the seed: the only place the default logins are listed. */
export function SeedCredentialsScreen({ summary, onContinue }: SeedCredentialsScreenProps) {
  const rows = [...summary.doctorsCreated, ...summary.staffCreated];

  const copyAll = async () => {
    if (await copyText(credentialsText(rows))) toast.success("Credentials copied");
    else toast.error("Copy failed. Use Download TXT instead.");
  };
  const download = () => {
    downloadCredentials(rows);
    toast.success(`Saved ${CREDENTIALS_FILENAME} to your Downloads folder`);
  };
  const print = () => {
    try {
      printCredentials(rows);
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Printing failed");
    }
  };

  return (
    <div className="space-y-5">
      <p className="text-sm">
        <span className="font-medium">{rows.length} staff accounts created</span>{" "}
        <span className="text-muted-foreground">
          ({summary.doctorsCreated.length} doctors, {summary.staffCreated.length} staff), plus your administrator
          account <span className="font-mono">{summary.adminUsername}</span>. {summary.wardsCreated.length} wards
          with {summary.totalBeds} beds are ready.
        </span>
      </p>

      <div className="rounded-lg border">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Username</TableHead>
              <TableHead>Display name</TableHead>
              <TableHead>Role</TableHead>
              <TableHead>Password</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {rows.map((row) => (
              <TableRow key={row.username}>
                <TableCell className="font-mono">{row.username}</TableCell>
                <TableCell>{row.displayName}</TableCell>
                <TableCell className="capitalize">{row.role}</TableCell>
                <TableCell className="font-mono">{row.defaultPassword}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>

      <div className="flex flex-wrap gap-2">
        <Button variant="outline" onClick={copyAll}><Copy /> Copy all</Button>
        <Button variant="outline" onClick={download}><Download /> Download TXT</Button>
        <Button variant="outline" onClick={print}><Printer /> Print slips</Button>
      </div>

      <Alert variant="warning">
        <AlertTitle>Save this list now</AlertTitle>
        <AlertDescription>
          It will not be shown again. Every account must change its password at first sign-in. If a password is
          lost, reset it in Settings → Users.
        </AlertDescription>
      </Alert>

      <Button className="w-full" onClick={onContinue}>Continue to app</Button>
    </div>
  );
}
