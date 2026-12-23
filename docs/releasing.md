# Releasing a desktop build

Bismi's desktop app checks GitHub Releases for updates via the Tauri v2 updater
plugin. Nothing auto-installs: an admin sees "Update available" in the app and
clicks **Update now**; the app downloads, verifies the signature, installs,
and restarts. The reception PC is the LAN server, so this briefly disconnects
every phone (~30s) — always do it after closing time.

## The signing key

The updater refuses to install anything that isn't signed with this project's
private key. **If the private key is lost, every already-installed copy of
the app can never receive another automatic update again** — they would all
need a fresh manual install (USB), same as before the updater existed.

- Private key file (on this dev PC only): `C:\Users\ahsaw\.tauri\bismi-update.key`
  — **back this up somewhere safe outside this machine** (a password manager,
  an encrypted drive). It was generated with no password; if you add one
  later, keep the password with it.
- Public key: embedded in `src-tauri/tauri.conf.json` under `plugins.updater.pubkey`.
  Safe to be public — it only lets the app *verify* an update, not produce one.

### Env vars the build needs

| Variable | Value |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | Contents of the `.key` file, or its path |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | The key's password, or empty if none |

### GitHub repo secrets (Settings → Secrets and variables → Actions)

Already set for `ahsawwn/Bismi-HMS` (confirmed via `gh secret list`):

```
TAURI_SIGNING_PRIVATE_KEY
TAURI_SIGNING_PRIVATE_KEY_PASSWORD
```

To set them again (e.g. after rotating the key):

```
gh secret set TAURI_SIGNING_PRIVATE_KEY < "C:\Users\ahsaw\.tauri\bismi-update.key"
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD
```

(The second command prompts for a value on stdin; pipe an empty string if the
key has no password.)

## First release with the updater — manual, once

The reception PC's currently installed build (v0.1.1) has no updater at all —
it has no way to check for or apply anything. **The first release that
includes the updater (v0.2.0) must be installed once by hand**, exactly like
every install before it (USB, run the `.exe`/`.msi`). After that, every
future release is one button inside the app.

## Releasing a new version (v0.2.0 onward)

1. Bump `version` in `src-tauri/tauri.conf.json`, `package.json`, and
   `src-tauri/Cargo.toml` (`[package] version`) — all three, kept in sync.
2. Commit: `git commit -am "chore: release vX.Y.Z"`
3. Tag and push: `git tag app-vX.Y.Z && git push origin master --tags`
4. Wait for the `.github/workflows/publish-desktop.yml` Action to finish. It
   builds the installer, signs it, and publishes a GitHub release (not a
   draft — `releases/latest` skips drafts, so the app would never see it)
   with the `.exe`, `.msi`, `.sig` files and a generated `latest.json`.
5. On the reception PC: the app shows "Update available" on its next
   6-hourly check, or immediately via Settings → About → **Check for updates**.
6. An admin clicks **Update now** — after closing time, never during OPD.

### Rollback

Tauri refuses to install an update whose version is *lower* than the running
one. If a release is bad:
- **Normal case**: fix forward — ship `X.Y.Z+1` with the fix.
- **Must roll back immediately**: copy the previous installer from
  `release/archive-old/` (or the prior GitHub release's assets) and reinstall
  manually, same as any manual install. The database lives in `%APPDATA%` and
  is untouched by reinstalling — nothing is lost.
