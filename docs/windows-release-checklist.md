# Cyrus Desktop 0.2.0 — release checklist

This checklist distinguishes automated build validation from checks that require a real Windows 11 device.

## Automated checks

- [ ] TypeScript and Vite production build passes.
- [ ] Rust application passes `cargo check`.
- [ ] Tauri creates `cyrus-desktop.exe`.
- [ ] NSIS installer is generated.
- [ ] CI verifies both output files and uploads the Windows x64 artifact.

## Windows 11 x64 smoke test

Perform these checks on a non-critical Windows account before announcing a stable release.

1. Install the NSIS package using the normal per-user/default path. Confirm Windows SmartScreen/Defender behavior and record any unsigned-publisher warning.
2. Launch Cyrus from the Start Menu and verify the main window opens without a blank screen or crash.
3. Navigate through Home, Files, Apps, System, Tasks and Settings.
4. Open Start using the Cyrus button; launch each pinned Cyrus page; launch a discovered application shortcut.
5. Press Ctrl+K, search for a Cyrus page and an installed app, and verify both result types.
6. In Files, browse Home, Desktop, Documents, Downloads and media folders when present; test Back, Forward, Up, Refresh and live filtering.
7. Create a uniquely named test folder, verify it exists in Explorer, then remove the test folder manually in Explorer.
8. Open a harmless text file and a folder from Cyrus. Confirm Windows handles each using its normal file association.
9. Refresh the Apps catalog and launch a harmless installed application.
10. Open each Settings shortcut and confirm it opens the intended official Windows Settings page.
11. Compare System values with Windows Task Manager / Settings. Refresh Tasks and confirm the process list remains responsive.
12. Test Ctrl+K, Escape, Alt+Left and Alt+Right; resize and maximize the window; test high-DPI scaling.
13. Leave Cyrus open for at least 30 minutes and test minimize/restore, sleep/resume and multiple display attachment if available.
14. Uninstall Cyrus from Windows Installed apps. Confirm Cyrus is removed and Explorer, Start, taskbar, user files and Windows sign-in continue to work.
15. Reinstall and repeat the basic launch and navigation checks.

## Release blockers

- Any crash, blank window, data loss, unexpected elevation, or incorrect launch target.
- Installer or uninstaller changing the Windows shell or registry shell values.
- Any missing output in the automated Windows x64 build.
- A release that is described as signed when no trusted signing certificate was used.

## Distribution status

The CI artifact is an unsigned Windows x64 preview installer. A public stable release additionally needs real-device smoke testing, a trusted code-signing certificate, a documented privacy/support contact, and a tested upgrade/uninstall path. Optional shell replacement is explicitly outside this release.
