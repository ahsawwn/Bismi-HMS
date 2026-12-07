# Mobile design system

The Flutter staff app (`flutter-app/`) follows these rules, so a doctor's phone, a
nurse's phone and the desktop app look like one product. The desktop theme
(`src/styles/globals.css`) is the reference; the phone is held to it, the way
`docs/pdf-design-system.md` holds every PDF to the lab report.

The numbers live in three files. Change a rule there, not in a screen:

| File | What |
| --- | --- |
| `lib/shared/theme/app_theme.dart` | Colours (`AppColors`, `StatusTone`), radii |
| `lib/shared/theme/tokens.dart` | `AppSpace`, `AppText`, `AppMotion`, `minTapTarget` |
| `lib/shared/theme/theme_components.dart` (+ `theme_text.dart`, `page_transition.dart`) | Material component themes, text slots, status bar, page transition |

Samples rendered from the real widgets: `docs/mobile-samples/`. They come from a
widget test, not a phone; see Verification below.

## Colours

Every surface colour is the sRGB of a desktop oklch token. Do not pick hex values
by eye: convert the desktop token.

| Token | Light | Dark | Desktop |
| --- | --- | --- | --- |
| background | `#FAFAF9` | `#151411` | `--background` |
| card | `#FFFFFF` | `#22201D` | `--card` |
| primary (teal) | `#067D6E` | `#55BCAA` | `--primary` |
| muted fill | `#F4F3F0` | `#262421` | `--muted` |
| muted text | `#6F6B65` | `#A6A49F` | `--muted-foreground` |
| destructive | `#D33A3C` | `#EA6A64` | `--destructive` |
| border | `#E1DFDC` | white 11% | `--border` |

The brief for this pass suggested Tailwind teal-600 `#0D9488`, `#0C0A09` dark
background and `#DC2626` red. Those are not the desktop's values (`--primary` is
`oklch(0.53 0.095 180)` = `#067D6E`, the dark background `oklch(0.19 …)` =
`#151411`), so the desktop conversions win: matching the desktop was the point.

Status tones (`StatusTone`) are for dots, borders and fills: success `#10B981`,
warning `#F59E0B`, danger `#DC2626`. They are too light for text on white, so
text uses `successColor` `#047857` and `warningColor` `#B45309` (in dark mode the
bright tone reads fine and is used directly).

## Type

System font only (Roboto on Android). No `google_fonts`: it adds 100 KB+ and the
desktop's Inter is close enough on screen. Source Sans 3 stays on paper.

| Style | Size / weight | Slot |
| --- | --- | --- |
| Display | 28 / w600, tight | `displaySmall` |
| Title (page heading) | 20 / w600 | `titleLarge` |
| App bar title | 18 / w600 | `appBarTheme` |
| Heading (card, empty state, dialog 17) | 16 / w600 | `titleMedium` |
| Subtitle | 16 / w500 | `titleSmall` |
| Row title | 15 / w600 | `ListTile` title |
| Body | 14 / w400 | `bodyMedium` |
| Row subtitle, field label | 13 | `ListTile` subtitle, `labelMedium` |
| Caption | 12, muted | `bodySmall` |
| Money | 15 / w600, tabular | `AppText.money` |

Numbers that line up (tokens, counts, readings, bed numbers, money) use
`AppText.tabular`. Doctors, lab and nurses never see money; the style exists so
any future desk screen formats it the same way.

Component text styles are built from `bodyMedium` (`font()` in
`theme_components.dart`) so they keep the font family; a bare `TextStyle` in a
component theme loses it.

## Spacing and radius

`AppSpace`: xs 4 · sm 8 · md 12 · lg 16 · xl 24 · xxl 32. Screens pad 16 at the
sides; cards sit 8 apart; section headers get 16 above.

| Radius | Value | Desktop |
| --- | --- | --- |
| Cards, FAB, dialogs | 12 | `rounded-xl` |
| Inputs, buttons, token block | 8 | `rounded-lg` |
| Chips, badges, small token label | 6 | `rounded-md` |
| Bottom sheet top corners | 16 | n/a |

## Components

- **Top bar.** 56 high, background colour, 1 px bottom border, no shadow, title
  18 w600. Tab pages show no back arrow; detail pages do. Right side: check-in,
  `ConnectionDot` (green / amber / red), notifications bell, `ProfileAvatar`.
- **Bottom nav** (`AppBottomNav`, not Material's `NavigationBar`). 64 high plus
  the system inset, top border. Open tab: filled icon and label in primary; others
  outlined and muted. No pill, no ripple, a selection haptic. Badges on
  Notifications and on the nurse's Patients tab. Every `NavDestination` names both
  icons. The lab shell has five tabs; the brief's four-tab limit would mean
  changing routes, which this pass did not do.
- **Cards** (`AppCard`). 12 radius, 1 px border, no shadow. A tappable card
  scales to 0.98 for 100 ms with a 4 % wash and a light haptic, never a ripple.
  `Card` from the theme is the same shape and is fine for static content.
- **Lists.** Queue rows are 72 high: leading 48 token block or 40 avatar, title
  15 w600, subtitle 13 muted, trailing chevron or badge. Groups get a
  `SectionHeader` ("WAITING · 3"). Dividers are 1 px at 8 % and inset 16.
  `AsyncList` gives skeleton → rows / empty / error, pull to refresh, an optional
  `header`, and 88 of bottom padding so a FAB never hides the last row.
- **Forms.** Filled fields, no outline at rest, 52 high, 8 radius; primary 1.5 px
  ring on focus; red border and 12 px red text on error. Primary action full
  width, 48 high, in a `StickyActionBar` (top border, safe-area padding); scroll
  content pads 80 at the bottom so the keyboard never hides the last field.
  Labels still float inside the field (Material's behaviour), not above it.
  Moving every form to a separate label row was left for a later pass.
- **Bottom sheets.** Short forms; drag handle 36 × 4; top corners 16; enter
  250 ms eased out (Material's default). Complex forms (consult, vitals) are
  full screen or full-height sheets with a sticky bar.
- **Dialogs** (`CompactDialog`, `confirm`, `askReason`). At most 320 wide, title
  17 w600, body 14 muted, actions stacked with the primary on top. Pass
  `destructive: true` to `confirm` for log out, remove or discard: a red button
  and a medium haptic.
- **Loading.** `SkeletonList` / `Skeleton`: a light band sweeps across every
  1.2 s. Never a bare spinner on an empty screen.
- **Empty.** `EmptyState`: 56 circle with a 28 icon, heading 16 w600, text 14
  muted at most 260 wide, optional action.
- **Errors.** `ErrorCard`: "Connection problem" (network) or "Could not load",
  the safe message, Retry. Expired sessions go back to sign-in through the auth
  controller.

## Motion and haptics

| What | How |
| --- | --- |
| Page change | Fade + 3 % upward slide, 200 ms, ease-out (`FadeSlidePageTransitionsBuilder`) |
| Card press | Scale 0.98, 100 ms |
| Bottom sheet | 250 ms ease-out |
| Skeleton | 1200 ms loop |

No bounce, no overshoot, no Rive or Lottie. Haptics: light on a card tap, Call
Next, Complete Consult, Save vitals and a normal confirm; medium on a destructive
confirm; selection click on a tab change and a swipe-to-read.

## Mobile rules

- Tap targets at least 44 (`minTapTarget`); icon buttons are 48.
- `SafeArea` on the bottom nav and every sticky bar; the top bar handles the
  status bar. Status and navigation bar icons follow the theme
  (`overlayStyle()`), also on pages with no app bar.
- Pull to refresh on every list. Android Back pops the route; the tab shells are
  roots.
- Scroll physics are the platform's (clamping on Android). Nothing overrides them.

## Screens

| Screen | Pattern |
| --- | --- |
| Doctor queue | "Today's Queue" + count; In consultation card (tinted, teal edge, "Called 6 min ago", Resume / Done); Waiting rows with a 48 token block; Recently done folded at the bottom; Call Next sticky above the tabs |
| Consult | Patient block read-only; collapsible section cards; sticky bar with "Saved 12s ago", Save Draft (outline), Complete Consult (filled) |
| Lab queue | In progress / Pending groups; card shows patient, wait, token · doctor · visit, test count badge |
| Lab result entry | One card per test; result field 52 high; calculated tests "Auto-computed" with a read-only value box; refused tests struck through with the reason in red; Complete Order disabled until every test is settled |
| Nurse beds | Ward chips scrolling sideways; 2 columns on a phone, 3 from 600 wide; border teal occupied, amber maintenance |
| Vitals | One full-width row per reading with its unit; border green in range, amber outside the clinical range, red impossible (visual only); save icon in the header and the sticky bar |
| Notifications | Today / Yesterday / Earlier; icon circle (red for urgent), title, body, time, unread dot; swipe marks read without opening |
| Profile | 80 avatar, name, role; Account, Attendance, App, Support sections; Log out outlined red |

There is no admin screen on the phone: admin, reception and accountant are
desktop-only (`UnsupportedRoleScreen`). An "Admin Today" page would be a new
feature and new routes, so it is not part of this system yet.

## Verification

Checked here: `flutter analyze`, `flutter test` (77 passing), and renders of
the doctor queue, lab queue, nurse beds, notifications and profile at 392 × 850
(6.1") light and dark and 360 × 640 (5") light, from a widget test with Roboto
loaded. Shadows draw as hard outlines in test renders; that is the test
renderer, not the app.

Still to check on a real phone, from the brief's list: keyboard over the vitals
form, page transitions and haptics by feel, a tablet, the call ringer after these
changes, session restore and offline consult save. None of that code changed
(listener, callkit, drafts, router), but it has not been re-run on a device.
