import { ApiError } from "@/shared/lib/api";

const PRINT_SETUP_CODES = new Set([
  "PRINT_SPOOL_FAILED",
  "PRINT_READER_MISSING",
  "PRINT_NO_PRINTER",
  "PRINT_RAW_FAILED",
]);

function isPrintSetupError(error: unknown): boolean {
  return error instanceof ApiError && PRINT_SETUP_CODES.has(error.code);
}

/**
 * A failed spool must not block the desk. The caller opens the generated PDF
 * for manual printing without marking it as printed (only a spool does that).
 */
export async function withPrintFallback(
  spool: () => Promise<unknown>,
  fallback: () => Promise<unknown>,
): Promise<void> {
  try {
    await spool();
  } catch (error) {
    if (!isPrintSetupError(error)) throw error;
    try {
      await fallback();
    } catch {
      throw new ApiError(
        "PRINT_UNAVAILABLE",
        "Direct printing is unavailable and the PDF could not be opened. Check the POS-80 printer and PDF viewer, then try again.",
      );
    }
    throw new ApiError(
      "PRINT_FALLBACK_OPENED",
      "Direct printing is unavailable. The slip was opened in your PDF viewer — print it from there. Check the POS-80 printer, then try again.",
    );
  }
}
