import { format, parseISO } from "date-fns";
import { RefreshCw } from "lucide-react";

import { cn } from "@/shared/lib/utils";
import type { QueueDisplay } from "../schemas/queueSchema";

interface QueueDisplayScreenProps {
  data: QueueDisplay | undefined;
  isPending: boolean;
  isError: boolean;
  errorMessage?: string;
  isFetching?: boolean;
}

function displayName(fullName: string, showFullName: boolean): string {
  if (showFullName) return fullName;
  return fullName.trim().split(/\s+/)[0] || fullName;
}

export function QueueDisplayScreen({
  data,
  isPending,
  isError,
  errorMessage,
  isFetching,
}: QueueDisplayScreenProps) {
  const inConsult = (data?.items ?? []).filter((item) => item.status === "in_consult");
  const waiting = (data?.items ?? []).filter((item) => item.status === "waiting");

  return (
    <div className="flex min-h-dvh flex-col bg-slate-950 px-4 py-6 text-slate-50 sm:px-8 sm:py-8">
      <header className="flex flex-wrap items-start justify-between gap-4 border-b border-slate-800 pb-6">
        <div>
          <p className="text-sm font-semibold tracking-[0.2em] text-emerald-400 uppercase">
            Bismi Complex Hospital
          </p>
          <h1 className="mt-2 text-3xl font-semibold tracking-tight sm:text-5xl">Patient queue</h1>
          {data && (
            <p className="mt-2 text-base text-slate-400 sm:text-xl">
              {format(parseISO(data.businessDate), "EEEE, d MMMM yyyy")}
            </p>
          )}
        </div>
        <div className="flex items-center gap-2 rounded-full border border-slate-800 px-3 py-1.5 text-xs text-slate-400 sm:text-sm">
          <RefreshCw className={cn("size-4", isFetching && "animate-spin")} aria-hidden="true" />
          Auto-refreshing every 5s
        </div>
      </header>

      {data?.message && (
        <p className="mt-6 rounded-lg border border-emerald-500/30 bg-emerald-500/10 px-4 py-3 text-center text-lg font-medium text-emerald-200 sm:text-2xl">
          {data.message}
        </p>
      )}

      <main className="flex-1 space-y-10 py-8">
        {isError ? (
          <div className="rounded-lg border border-red-500/30 bg-red-500/10 p-8 text-center">
            <p className="text-2xl font-semibold text-red-200">Queue display unavailable</p>
            <p className="mt-2 text-base text-red-200/80">
              {errorMessage ?? "Retrying automatically…"}
            </p>
          </div>
        ) : isPending ? (
          <p className="text-center text-xl text-slate-400">Loading queue…</p>
        ) : (
          <>
            <section aria-labelledby="now-serving">
              <h2
                id="now-serving"
                className="mb-4 text-sm font-semibold tracking-[0.2em] text-slate-400 uppercase"
              >
                Now serving
              </h2>
              {inConsult.length === 0 ? (
                <p className="rounded-lg border border-dashed border-slate-800 p-8 text-center text-2xl text-slate-500">
                  Waiting for the next token
                </p>
              ) : (
                <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
                  {inConsult.slice(0, 6).map((item) => (
                    <div
                      key={`${item.tokenLabel}-${item.patientName}`}
                      className="rounded-xl border border-emerald-500/40 bg-emerald-500/10 p-6"
                    >
                      <p className="text-5xl font-semibold tracking-tight text-emerald-300 sm:text-7xl">
                        {item.tokenLabel}
                      </p>
                      <p className="mt-4 text-2xl font-medium sm:text-3xl">
                        {displayName(item.patientName, data?.showFullName ?? false)}
                      </p>
                      <p className="mt-1 text-base text-slate-400">{item.doctorName}</p>
                    </div>
                  ))}
                </div>
              )}
            </section>

            <section aria-labelledby="next-up">
              <h2
                id="next-up"
                className="mb-4 text-sm font-semibold tracking-[0.2em] text-slate-400 uppercase"
              >
                Next up
              </h2>
              {waiting.length === 0 ? (
                <p className="text-lg text-slate-500">No waiting tokens.</p>
              ) : (
                <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4 xl:grid-cols-6">
                  {waiting.slice(0, 12).map((item) => (
                    <div
                      key={`${item.tokenLabel}-${item.patientName}`}
                      className="rounded-lg border border-slate-800 bg-slate-900/60 p-4"
                    >
                      <p className="text-3xl font-semibold text-slate-100 sm:text-4xl">{item.tokenLabel}</p>
                      <p className="mt-2 truncate text-lg text-slate-300">
                        {displayName(item.patientName, data?.showFullName ?? false)}
                      </p>
                      <p className="truncate text-xs text-slate-500">{item.doctorName}</p>
                    </div>
                  ))}
                </div>
              )}
            </section>
          </>
        )}
      </main>

      <footer className="border-t border-slate-800 pt-4 text-xs text-slate-500 sm:text-sm">
        Please have your token ready at the consultation room.
      </footer>
    </div>
  );
}
