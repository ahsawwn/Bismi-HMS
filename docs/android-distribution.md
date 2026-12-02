# Bismi Android APK — Distribution

## Files
- releases\android\Bismi-arm64.apk — for most phones (2018 or newer)
- releases\android\Bismi-arm32.apk — for old budget phones (pre-2018, 32-bit Android)

Not `dist\`: the desktop build (`pnpm build`) empties that folder.

## Install via USB cable (recommended)
1. On phone: Settings → About Phone → tap Build Number 7 times
2. Settings → System → Developer Options → enable USB Debugging
3. Connect USB, accept the "Allow USB debugging" prompt
4. On PC: adb install -r releases\android\Bismi-arm64.apk

## Install without cable
1. Copy Bismi-arm64.apk to phone (Google Drive, email, WhatsApp file)
2. Tap the APK on phone
3. Allow "Install from unknown sources" when prompted
4. Install

## First launch
1. Open Bismi app
2. Server address: http://<desktop-LAN-IP>:3777
3. Login with staff credentials from Settings → Users on desktop

## Recover lost keystore
If bismi-release.keystore is lost, you cannot update the app on installed phones — you must uninstall + reinstall with a new keystore. Back up the keystore file NOW.

Keystore location: flutter-app\android\app\bismi-release.keystore
Password file: docs\android-keystore-password.txt
