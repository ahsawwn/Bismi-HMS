# Mobile setup (Flutter)

The staff phone app is a separate Flutter project in `flutter-app/`. It is for **doctors and lab
staff on Android phones**. Doctors on Chromebooks keep using the web app at
`http://<lan-ip>:3777`; reception, admin, pharmacy and accounts use the desktop app.

The phone app has no local server. It calls the same Axum endpoints as the web app, at the LAN
address staff enter on the connect screen.

## Status (2026-12-01)

Connect, sign-in, session restore, role-based navigation and read-only queues work. Consult and
lab detail screens are placeholders. There is no offline cache, no background notification and
no staff-call ring yet.

Verified on a phone (Infinix X6880, Android 15) against a throwaway database over Wi-Fi: connect,
wrong password, doctor queue, lab queue, reception refused, session kept after a kill, server
down and back, expired session, change server.

Built with Flutter 3.50.1. Two pins in `android/app/build.gradle.kts` matter: `compileSdk` 37
(the plugins require it) and `targetSdk` 36 (37 adds a local-network permission dialog). The
`ndkVersion` there must match an NDK installed on the build machine.

`flutter_callkit_incoming` adds permissions to the merged manifest, including camera and
microphone. The app requests none of them; review them before a fleet rollout.

## Prerequisites (Windows)

1. **Flutter SDK**, stable channel: unpack it to `C:\flutter` (a path without spaces) and add
   `C:\flutter\bin` to the user `PATH`.
2. **JDK 17**. Android Studio's bundled JBR is newer, so point Flutter at 17 explicitly:

   ```powershell
   flutter config --jdk-dir "C:\Program Files\Java\jdk-17"
   ```

3. **Android SDK** (Android Studio → SDK Manager): a recent SDK platform, Build-Tools,
   Platform-Tools and Command-line Tools. If Flutter does not find it:

   ```powershell
   flutter config --android-sdk "$env:LOCALAPPDATA\Android\Sdk"
   ```

4. **Developer Mode** (Settings → System → For developers): Flutter plugins need symlinks.
5. Accept the SDK licences, then check; the Android toolchain row must be green:

   ```powershell
   flutter doctor --android-licenses
   ```

   ```powershell
   flutter doctor -v
   ```

Gradle's cache and build output take several GB. If C: is tight, set `GRADLE_USER_HOME` to
another drive.

## Commands

Run these in `flutter-app/`.

| Task | Command |
| --- | --- |
| Get packages | `flutter pub get` |
| Generate models (freezed/json, output is committed) | `dart run build_runner build` |
| Run on a phone | `flutter run` |
| Analyze / test | `flutter analyze` / `flutter test` |
| Build an APK | `flutter build apk` (add `--debug` for a debug build) |

## Connecting a phone

- The phone must be on the same Wi-Fi subnet as the server PC: the LAN guard admits that /24
  only. Port 3777 must be allowed through Windows Firewall.
- Staff type the address (for example `192.168.1.10:3777`). There is no mDNS discovery.
- The server is plain HTTP unless the TLS certificate pair is installed
  (`docs/lan-setup.md`), so the app must allow cleartext traffic. With TLS on, staff enter
  `https://…` and the phone must trust the hospital CA.

## Debug vs release signing

Each machine has its own debug key, and Android refuses an update signed with a different one.
For a fleet, create one release keystore, back it up off the build machine, and sign every
release with it. Never commit the keystore or `key.properties`.

The Flutter app has a different application id from the old one, so it installs beside it.
Uninstall the old Bismi app from each phone by hand.

## Known device behaviour

Infinix/Tecno XOS ("Hiber") freezes backgrounded apps and drops their sockets despite a
foreground service and battery exemption (seen on an Infinix X6880, Android 15, 2026-11-30).
Plan background notifications for that: an open SSE socket alone will not be reliable there.

Measured with the Flutter listener on the same phone (release build, battery-exempt, 2026-12-01):
the process was frozen and its sockets destroyed between 4 and about 45 seconds after the app left
the screen. Calls sent after that did not ring. On unfreeze the app reconnects and rings calls
under 2 minutes old; older ones stay unread. XOS settings (auto-start, allowing background
activity, locking the app in Recents) have not been tested.

Push wake (FCM) gets past the freeze: with the process frozen and its sockets destroyed, a Call
Staff rang full screen 4–5 seconds later, both with the phone in use and locked (3 calls, same
phone, 2026-12-01). Each was made within seconds of the freeze; hours of idling are untested. Setup:

1. Firebase console → project `bismi-complex-hospital` → add an Android app with package name
   `com.bismicomplex.bismi_staff` (the existing `com.bismi.hospital` app is the old Tauri one).
2. Save its `google-services.json` in `flutter-app/android/app/` and rebuild the APK.
3. Run the server with `fcm-key.json` in `%APPDATA%/bismi-complex-hospital/` and restart it.
