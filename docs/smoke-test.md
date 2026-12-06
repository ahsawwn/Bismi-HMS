# Combined smoke test — Android polish (Dec 2026)

Status of each check after `chore(polish): android ui polish`. "Manual" means it needs a real
phone, a staff login or a running hospital database, which the automated session did not have.

## Automated (run, passing)

- `flutter analyze` — no issues
- `flutter test` — 77 passed (confirm/reason dialogs now use a filled primary action; tests updated)
- `pnpm tsc --noEmit` — clean
- `cargo check` — clean
- No backend or React code changed in this pass.

## Desktop (Windows) — manual

- [ ] Admin login → no shift gate, amber banner
- [ ] Reception login → shift gate when no shift open, normal flow when open
- [ ] Register patient → NewVisitDialog → token printed
- [ ] Partial payment Rs 200 of 500 → charge partial, day book shows 200
- [ ] Patient billing → bulk collect remainder, split 100 cash + 200 card → charge paid
- [ ] Close shift with OTP → day book finalizable
- [ ] NewVisit, CollectPayment, AddPatient, BulkAssign: same header/body/footer
- [ ] No dialog overflows at 1366×768 and 1920×1080

## Android (real phone) — manual

- [ ] Doctor login → queue loads (skeleton first, then tokens)
- [ ] Nurse login → beds for assigned ward, patient opens
- [ ] Record vitals → full-screen sheet, keyboard lifts the sticky Save bar
- [ ] No tap target under 48dp (theme enforces it for icon/text buttons; list rows tap whole row)
- [ ] Bell and Notifications tab badge update on a new notification; nurse Patients badge = overdue vitals
- [ ] Side-by-side with desktop: teal primary, borders, radii match
- [ ] System dark mode looks right (dot colours lightened for dark)

## Combined — manual

- [ ] Doctor phone "Call Staff" → reception desktop toast within 2s, bell increments
- [ ] Reception registers patient → doctor phone queue within 5s (queue polls every 10s, so up to 10s
      without an SSE event — expected, not a regression)
- [ ] Nurse records vitals → desktop visit detail within 10s
- [ ] Lab phone approves print → reception desktop prints the pdfme lab report

The notification pipeline (listener service, push wake, CallKit) was not touched; only the in-app
widgets around it changed.
