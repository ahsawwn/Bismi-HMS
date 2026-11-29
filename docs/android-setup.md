# Android setup (Tauri v2 mobile)

The Android app is a second build target of this repo: the same React SPA inside a native
Tauri shell, talking to the desktop's Axum server at `http://{lan-ip}:3777`. It has no local
database and runs no server.

## Status: `init` works (2026-11-30)

`src-tauri/gen/android/` is generated and committed (its own `.gitignore` keeps build output,
`local.properties` and keystore files out). Earlier attempts failed on a missing SDK
(2026-11-29) and then on an NDK that was still downloading (`source.properties` missing).

Reference machine: JDK 17 at `C:\Program Files\Java\jdk-17`, SDK platforms 34/36/37,
build-tools 36, NDK 30.0.16248370, cmdline-tools, LLVM, all four Rust Android targets.
Android Studio's bundled JBR is JDK 25: point `JAVA_HOME` at JDK 17 instead.

### Low disk space on C:

The emulator wants 12 GB free for a phone AVD's userdata, and the desktop `src-tauri/target`
alone can pass 60 GB. If C: is tight, keep Android build output and the test AVD on another
drive (session-only variables, nothing permanent):

```powershell
$env:CARGO_TARGET_DIR="D:\bismi-build\cargo-target"; $env:GRADLE_USER_HOME="D:\bismi-build\gradle-home"; $env:ANDROID_AVD_HOME="D:\android-avd"
```

`-datadir` and `-partition-size` do **not** move or shrink the userdata partition; create a
separate AVD under `ANDROID_AVD_HOME` and set `disk.dataPartition.size=4G` in its `config.ini`.

### Symlinks need Windows Developer Mode

`pnpm tauri android build|dev` symlinks the built `.so` into `app/src/main/jniLibs/<abi>/` and
fails with "Creation symbolic link is not allowed for this system" unless **Settings → System →
For developers → Developer Mode** is on. Without it, let the Tauri build fail at that step,
copy the `.so` from `$CARGO_TARGET_DIR/<target>/debug/` into `jniLibs/<abi>/` yourself, then
run `gradlew assembleX86_64Debug -x rustBuildX86_64Debug` in `src-tauri/gen/android`.
Run outside the Tauri CLI, Gradle also needs `JAVA_HOME` pointing at JDK 17 (not the JVM 8
on `PATH`) and `ANDROID_HOME` set to the SDK:

```powershell
$env:JAVA_HOME="C:\Program Files\Java\jdk-17"; $env:Path="$env:JAVA_HOME\bin;$env:Path"; $env:ANDROID_HOME="$env:LOCALAPPDATA\Android\Sdk"
```

### Verified: PDF viewing and offline strip (2026-11-30)

`save_pdf_and_open` called from the APK's WebView returned
`content://com.bismi.hospital.fileprovider/my_cache_images/pdf/rx-test.pdf` and opened it in
the system viewer (Google Drive's `PdfViewerActivity`, with Save-to-Drive and share). The offline
strip appeared after requests timed out and cleared on its own once they succeeded again. The
emulator keeps a wired `eth0`, so `svc wifi disable` and airplane mode do not cut the server off;
test real Wi-Fi loss on a phone.

### Verified on the emulator (API 37 image, debug x86_64 APK)

Connect screen renders, `get_local_ip` shows the device IP, Test connection to an address with
no server fails with "Server unreachable" after the 6 s probe deadline, no CSP/CORS errors in
`adb logcat`. Back on the first screen parks the app (see `MainActivity.kt`) instead of
finishing it, which aborted the process. `adjustResize` keeps buttons above the keyboard.

## Install the prerequisites (Windows)

1. **JDK 17**: install Temurin 17 (`winget install EclipseAdoptium.Temurin.17.JDK`).
2. In Android Studio → **SDK Manager**:
   - *SDK Platforms*: Android 14 (API 34).
   - *SDK Tools*: Android SDK Build-Tools 34, Android SDK Platform-Tools, Android SDK
     Command-line Tools (latest), **NDK (Side by side)** r27.
3. **LLVM** (for `libclang`): `winget install LLVM.LLVM`.
4. Set user environment variables (PowerShell), then open a new terminal. Use the JDK
   folder that Temurin actually installed:

   ```powershell
   [Environment]::SetEnvironmentVariable("JAVA_HOME", "C:\Program Files\Java\jdk-17", "User")
   ```

   ```powershell
   [Environment]::SetEnvironmentVariable("ANDROID_HOME", "$env:LOCALAPPDATA\Android\Sdk", "User")
   ```

   ```powershell
   $ndk = Get-ChildItem "$env:LOCALAPPDATA\Android\Sdk\ndk" | Sort-Object Name -Descending | Select-Object -First 1; [Environment]::SetEnvironmentVariable("NDK_HOME", $ndk.FullName, "User")
   ```

   ```powershell
   [Environment]::SetEnvironmentVariable("LIBCLANG_PATH", "C:\Program Files\LLVM\bin", "User")
   ```

   Put `%JAVA_HOME%\bin` ahead of the old Java 8 entry on `PATH` (or remove Java 8), and add
   `%ANDROID_HOME%\platform-tools` so `adb` works.
5. Rust targets:

   ```powershell
   rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
   ```

6. Check, in a new terminal (`java -version` must report 17):

   ```powershell
   java -version
   ```

   ```powershell
   pnpm tauri android init
   ```

## Already in place (no toolchain needed)

- `tauri-plugin-http` (Rust, registered in `lib.rs`) and `@tauri-apps/plugin-http`;
  `capabilities/default.json` allows `http://*:*`.
- Android routes every call through the native HTTP plugin (`shared/lib/transport.ts`).
- Connect-to-server screen (`features/connect/`), with this device's LAN IP shown from the
  IPC-only `get_local_ip` command; store-backed server URL and session token; offline strip.
- Mobile builds skip SQLite and the embedded Axum server (`lib.rs` setup).

## Milestone 1 config (in `src-tauri/gen/android/`)

- `AndroidManifest.xml`: `usesCleartextTraffic="true"` for every build type,
  `networkSecurityConfig`, and the permissions INTERNET, ACCESS_NETWORK_STATE,
  ACCESS_LOCAL_NETWORK, RECEIVE_BOOT_COMPLETED, FOREGROUND_SERVICE,
  FOREGROUND_SERVICE_DATA_SYNC, POST_NOTIFICATIONS, WAKE_LOCK.
- `res/xml/network_security_config.xml`: `<base-config cleartextTrafficPermitted="true"/>`.
- `app/build.gradle.kts`: `targetSdk = 34` (below 37 on purpose, to avoid the runtime
  local-network permission dialog); `compileSdk` stays 37.
- CSP lives in `src-tauri/tauri.android.conf.json`, which Tauri merges for Android only, so
  the desktop window keeps `csp: null`. It allows `http://*:*` (plain-http LAN) and
  `https://*:*`, inline styles (sonner, Radix) with `dangerousDisableAssetCspModification:
  ["style-src"]` so Tauri's nonces don't cancel `'unsafe-inline'`, and `blob:`/`data:` for PDFs.
