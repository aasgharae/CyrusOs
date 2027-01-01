# Cyrus Desktop — release checklist

This checklist distinguishes automated build validation from checks that require real Windows devices.

## Automated checks

- [ ] TypeScript and Vite production build passes.
- [ ] Rust application passes cargo check.
- [ ] Tauri creates cyrus-desktop.exe.
- [ ] NSIS installer is generated and uploaded.
- [ ] CI is green on the main branch.

## Windows 10 22H2 x64 smoke test — required

1. Test on a clean Windows 10 22H2 x64 VM or device, not only a developer machine.
2. Confirm WebView2 Runtime is present or that the installer bootstrap flow installs it successfully.
3. Install Cyrus as a standard user and record SmartScreen/Defender behavior.
4. Launch Cyrus and confirm there is no blank window, crash or missing WebView2 error.
5. Navigate Home, Files, Apps, System, Tasks and Settings.
6. Switch Modern, Imperial and Persian Dark; close/reopen Cyrus and confirm the selected theme persists.
7. Test Start, application launch, Ctrl+K, Escape, file navigation and folder creation.
8. Confirm Settings shortcuts open their intended Windows 10 Settings pages; unsupported pages must fail gracefully.
9. Confirm System reports Windows 10 and process monitoring remains responsive.
10. Leave Cyrus open for 30 minutes; test minimize/restore and sleep/resume.
11. Uninstall Cyrus and confirm Windows Explorer, Start, taskbar, sign-in and user files remain untouched.

## Windows 11 x64 smoke test — required

Repeat the installation, navigation, theme persistence, file, app, system, keyboard, sleep/resume and uninstall checks on Windows 11 x64. Also test high-DPI scaling and multiple displays where available.

## Release blockers

- Any crash, blank window, data loss, unexpected elevation or incorrect launch target.
- WebView2 bootstrap/install failure on a clean supported Windows 10 system.
- Installer or uninstaller changing the Windows shell or registry shell values.
- Missing executable or installer output in CI.
- Describing the installer as signed when no trusted signing certificate was used.

## Distribution status

A successful CI artifact is an unsigned preview installer, not proof of Windows 10 runtime compatibility. Stable release additionally requires clean-device testing on Windows 10 22H2 and Windows 11, a trusted code-signing certificate, documented privacy/support contact, and tested upgrade/uninstall paths. Windows 10 standard support ended in October 2025; communicate that security status to users.
