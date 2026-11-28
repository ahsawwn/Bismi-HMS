# LAN setup: HTTPS, custom CA, and `bismi.local`

One computer (the owner's PC) hosts the app and the SQLite database. Reception/lab
desktops, doctor phones, and the waiting-room display all open the same site at
`https://bismi.local:3777`. The name resolves only on the LAN via mDNS, and the
custom certificate keeps bearer tokens off the wire in plain text.

## On the host (once)

1. In the project folder, run:

   ```powershell
   .\scripts\generate-lan-cert.ps1
   ```

   This writes to `%APPDATA%\bismi-complex-hospital\tls\`:

   | File | Purpose |
   | --- | --- |
   | `ca.crt` | Give this to staff/doctor devices |
   | `ca.key`, `ca.pfx` | Host-only CA keys; keep private |
   | `cert.pem`, `key.pem` | Server certificate and key read by the app |

   The certificate covers `bismi.local`, `localhost`, `127.0.0.1`, and the host's
   LAN IPv4 addresses detected when it runs. If the host IP changes, rerun the
   script; it reuses the CA and refreshes the IP SANs.

2. Restart the hospital app. The console should say it is listening on
   `https://bismi.local:3777`. If it says plain HTTP, one of `cert.pem`/`key.pem`
   is missing.

3. Start name advertisement (keep it running while the app is used):

   ```powershell
   node scripts\advertise-bismi-local.mjs
   ```

   It answers `bismi.local` queries on UDP 5353. Allow UDP 5353 through Windows
   Firewall. The script prefers `192.168.*`/`10.*` addresses over virtual
   adapters; override it with `$env:BCH_LAN_IP = "192.168.1.50"` if it picks the
   wrong interface. If mDNS is unavailable, add `bismi.local <host-ip>` to each
   device's hosts file, or use the router's local DNS; the certificate already
   includes the IP address as a SAN.

## On every staff / doctor device

1. Copy `ca.crt` to the device. Install it as a **trusted root CA**:
   - **Windows:** open the file → Install certificate → Local Machine →
     Trusted Root Certification Authorities.
   - **Android:** Settings → Security → Encryption & credentials →
     Install from storage → CA certificate.
   - **iPhone/iPad:** open the file → Settings → General → VPN & Device
     Management → install/trust the certificate.
2. Open `https://bismi.local:3777/login`. Do not use the raw `http://IP:3777`
   address for phones: plain HTTP is not a secure context, so the service worker
   cannot register and the PWA install option will not appear.
3. Desktop app users can also use **LAN connection** and enter
   `https://bismi.local:3777`.

Only `ca.crt` should ever be distributed. Never copy `ca.key`, `ca.pfx`,
`key.pem`, or the database outside the host. Do not forward port 3777 to the
internet.
