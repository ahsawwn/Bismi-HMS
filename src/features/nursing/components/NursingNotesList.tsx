import { format } from "date-fns";

import { parseUtc, type AdmissionNote } from "../schemas/nursingSchema";

/** Oldest first, read-only: notes are append-only and written on the phone. */
export function NursingNotesList({ notes }: { notes: AdmissionNote[] }) {
  return (
    <ol className="space-y-3">
      {notes.map((note) => (
        <li key={note.id} className="rounded-md border p-3">
          <div className="flex flex-wrap items-baseline justify-between gap-2 text-sm">
            <span className="font-medium">
              {note.createdByName}
              <span className="ml-1.5 font-normal text-muted-foreground">{note.createdByRole}</span>
            </span>
            <span className="text-muted-foreground tabular">
              {format(parseUtc(note.createdAt), "dd MMM yyyy, h:mm a")}
            </span>
          </div>
          <p className="mt-1.5 whitespace-pre-wrap text-sm">{note.note}</p>
        </li>
      ))}
    </ol>
  );
}
