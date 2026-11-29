# Android setup (Tauri v2 mobile)

The Android app is a second build target of this repo: the same React SPA inside a native
Tauri shell, talking to the desktop's Axum server at `http://{lan-ip}:3777`. It has no local
database and runs no server.

## Status: blocked on the toolchain (re-checked 2026-11-30)

`pnpm tauri android init --ci` still fails before generating anything. The SDK is now
found, but the NDK is not:

```
Info Using Android Studio's default Java installation: C:\Program Files\Android\Android Studio\jbr
Info ANDROID_HOME not set, trying to locate Android SDK...
Info Using installed Android SDK: C:\Users\<user>\AppData\Local\Android/Sdk
failed to ensure Android environment: Android NDK not found. Make sure the NDK is installed and the NDK_HOME environment variable is set.
Error failed to ensure Android environment: Android NDK not found. Make sure the NDK is installed and the NDK_HOME environment variable is set.
```

What the machine has now (first check on 2026-11-29 found no SDK at all):

| Prerequisite | Found | Needed |
| --- | --- | --- |
| JDK | Java 1.8.0_231 on `PATH`; Android Studio's JBR is OpenJDK **25**; `JAVA_HOME` unset | JDK **17** in `JAVA_HOME`. JDK 25 is newer than the Gradle version in Tauri's Android template supports, so don't rely on the JBR. |
| Android SDK | `%LOCALAPPDATA%\Android\Sdk` with only `emulator`, `licenses`, `system-images/android-37.0`; `ANDROID_HOME` unset | `platform-tools`, `platforms;android-34`, `build-tools;34.0.0`, `cmdline-tools;latest` |
| Android NDK | **Missing**; `NDK_HOME` unset | NDK r27 (Side by side) |
| libclang (LLVM) | No; `LIBCLANG_PATH` unset | LLVM, for crates that use bindgen |
| Rust Android targets | No; only `x86_64-pc-windows-msvc` | the four targets below |

`src-tauri/gen/android/` was not created, so the manifest, network-security config and
Gradle changes can't be made yet.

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
   [Environment]::SetEnvironmentVariable("JAVA_HOME", "C:\Program Files\Eclipse Adoptium\jdk-17.0.13.11-hotspot", "User")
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

Once `init` succeeds it creates `src-tauri/gen/android/`, and Milestone 1 (cleartext LAN
config, manifest permissions, `targetSdk = 34`, CSP) can continue.
