# Android setup (Tauri v2 mobile)

The Android app is a second build target of this repo: the same React SPA inside a native
Tauri shell, talking to the desktop's Axum server at `http://{lan-ip}:3777`. It has no local
database and runs no server.

## Status: blocked on the toolchain (2026-11-29)

`pnpm tauri android init --ci` failed on the dev machine before generating anything:

```
Info ANDROID_HOME not set, trying to locate Android SDK...
failed to ensure Android environment: Android SDK not found. Make sure the SDK and NDK
are installed and the ANDROID_HOME and NDK_HOME environment variables are set.
Error failed to ensure Android environment: Android SDK not found. ...
[ELIFECYCLE] Command failed with exit code 1.
```

What the machine had at the time:

| Prerequisite | Found |
| --- | --- |
| JDK 17+ | No. Only Java 1.8.0_231 is on `PATH`, which is too old for the Android Gradle Plugin. `JAVA_HOME` is unset. |
| Android SDK | No. Nothing at `%LOCALAPPDATA%\Android\Sdk`; `ANDROID_HOME` is unset. |
| Android NDK | No. `NDK_HOME` is unset. |
| libclang (LLVM) | No. `LIBCLANG_PATH` is unset; no `C:\Program Files\LLVM`. |
| Rust Android targets | No. Only `x86_64-pc-windows-msvc` is installed. |

`src-tauri/gen/android/` was not created, so the manifest, network-security config and
Gradle changes cannot be made yet.

## Install the prerequisites (Windows)

1. **Android Studio** (latest stable). It ships a JDK (JetBrains Runtime 21), which is
   enough; you do not need a separate JDK 17.
2. In Android Studio → **SDK Manager**:
   - *SDK Platforms*: Android 14 (API 34).
   - *SDK Tools*: Android SDK Build-Tools, Android SDK Platform-Tools, Android SDK
     Command-line Tools (latest), **NDK (Side by side)** r27 LTS.
3. **LLVM** (for `libclang`, used by some crates' bindgen): `winget install LLVM.LLVM`.
4. Set user environment variables (PowerShell, then open a new terminal):

   ```powershell
   [Environment]::SetEnvironmentVariable("JAVA_HOME", "C:\Program Files\Android\Android Studio\jbr", "User")
   [Environment]::SetEnvironmentVariable("ANDROID_HOME", "$env:LOCALAPPDATA\Android\Sdk", "User")
   ```

   ```powershell
   $ndk = Get-ChildItem "$env:LOCALAPPDATA\Android\Sdk\ndk" | Sort-Object Name -Descending | Select-Object -First 1
   [Environment]::SetEnvironmentVariable("NDK_HOME", $ndk.FullName, "User")
   ```

   ```powershell
   [Environment]::SetEnvironmentVariable("LIBCLANG_PATH", "C:\Program Files\LLVM\bin", "User")
   ```

   Put `%JAVA_HOME%\bin` ahead of the old Java 8 entry on `PATH`, or remove Java 8.
5. Rust targets:

   ```powershell
   rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
   ```

6. Check, in a new terminal:

   ```powershell
   java -version            # must report 17 or newer
   ```

   ```powershell
   pnpm tauri android init
   ```

Once `init` succeeds it creates `src-tauri/gen/android/`, and Milestone 1 (HTTP plugin,
cleartext LAN config, manifest permissions, `targetSdk = 34`) can continue.
