import type { UltrasoundForm } from "../schemas/gynecForms";
import type { Pregnancy, UltrasoundReport } from "../schemas/gynecSchema";
import { asInput } from "./fields";

/** Form values from a saved report, or a fresh dating scan (pelvic without a pregnancy). */
export function defaultsFor(r: UltrasoundReport | undefined, pregnancy: Pregnancy | null): UltrasoundForm {
  return {
    scanType: r?.scanType ?? (pregnancy ? "obstetric_dating" : "pelvic"),
    pregnancyId: r?.pregnancyId ?? pregnancy?.id ?? null,
    scanDate: r?.scanDate ?? null,
    referralReason: r?.referralReason ?? "",
    gestationalAgeWeeks: asInput(r?.gestationalAgeWeeks ?? pregnancy?.gestation?.weeks),
    gestationalAgeDays: asInput(r?.gestationalAgeDays ?? pregnancy?.gestation?.days),
    bpdMm: asInput(r?.bpdMm), hcMm: asInput(r?.hcMm), acMm: asInput(r?.acMm), flMm: asInput(r?.flMm),
    efwGrams: asInput(r?.efwGrams), afiCm: asInput(r?.afiCm), fetalHeartRate: asInput(r?.fetalHeartRate),
    placentaPosition: r?.placentaPosition ?? null, placentaGrade: r?.placentaGrade ?? null,
    fetalPresentation: r?.fetalPresentation ?? null, numberOfFetuses: asInput(r?.numberOfFetuses ?? 1),
    uterusSize: r?.uterusSize ?? "", ovariesFindings: r?.ovariesFindings ?? "", freeFluid: r?.freeFluid ?? false,
    findings: r?.findings ?? "", impression: r?.impression ?? "",
  };
}
