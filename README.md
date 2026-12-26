# Bird
An independent Minecraft Java Edition launcher based on Polyfrost OneClient 2.16.1. This source package contains no game files or prebuilt executable. This Windows x64 build was cross-compiled on Linux. Windows runtime behaviour is untested.

## Build on Windows x64
1. Extract the entire ZIP to a short path such as C:\Bird. Keep the hidden .cargo and .sqlx directories.
2. Install Visual Studio Build Tools with Desktop development with C++ and the Windows SDK, Git, CMake, Python 3 and Rust stable (MSVC, 1.97 or newer). Use a fresh terminal. Building needs internet access for Cargo dependencies and Skia.
3. In the extracted directory containing Cargo.toml, run `.\Build-Bird.cmd` from PowerShell. If the build succeeds, open `dist\Bird.exe`. This is an unsigned application. Keep it at a stable location for shortcuts.
4. Alternatively put the extracted contents at the root of a GitHub repository you control, including .github, .cargo and .sqlx. Run the manual “Build Bird for Windows” workflow in Actions and extract the Bird-Windows-x64 artifact if successful. No publication workflow is enabled.

## First run checks
Confirm the Bird wordmark, white navigation bar and blue accent. Choose a fresh game folder. Keep existing worlds backed up. Sign in through Microsoft's own sign-in page, select a Java Edition installation you own, and test launching a vanilla instance before enabling mods. Restart Bird to confirm it remembers the selected instance. Check that the original launcher still opens separately.

## Changes made 26 December 2026
- Original bird artwork in branding/Bird.png, app icons, startup, English onboarding and tray branding.
- Bird Light is the default, with parallax initially off. Home uses a raised launch card and a solid navigation bar. The version artwork and recent instances remain. Alternative themes are available in settings.
- New default data path under BirdLauncher/Bird, separate Windows IPC pipe and birdlauncher URL scheme. Explicit path overrides and imported folders can still share files.
- Upstream launcher self-updates are disabled. Obtain future fixes by reviewing and rebuilding the source. Game and mod downloads remain enabled. Crash reporting defaults to off.
- The original Rust crate names, OneClient bundle and import labels, third-party service references and upstream credits remain. Microsoft authentication, Polyfrost services, translations, mods and other external integrations depend on upstream availability and configuration. No separate service credentials are included for Bird.
- The Windows script builds the GUI only. Other platforms and installer packaging have not been validated. The original publishing workflows are excluded.

## Windows build notes
The build script checks the target OS to embed the Windows icon from a Linux host. The supplied release used Rust 1.101, the x86_64-pc-windows-msvc target, LLVM 19, a Windows SDK and MSVC CRT, with release profile overrides opt-level 1, lto false, debug 0 and 16 codegen units. Dependencies were cached locally from the locked versions, including the pinned plusrenderer commit. The Windows script uses the original release profile.

## Credits
Derived from Polyfrost and contributors' OneLauncher / OneClient, GPL-3.0-only. See LICENSE, ATTRIBUTION.md and UPSTREAM-README.md. Bird is an independent modification, unaffiliated with Mojang, Microsoft or Polyfrost.


## Windows builds

The Windows build remains a native Rust application. Run `Build-Bird.cmd` on Windows with Rust 1.97+, the MSVC C++ Build Tools, and WiX Toolset v3.14.1 installed. The script compiles the Rust executable and uses `cargo-packager` to create both Windows installer formats:

- `dist/Bird.exe` — standalone Rust application
- `dist/Bird-Setup.exe` — NSIS setup installer
- `dist/Bird.msi` — WiX Windows Installer package

The GitHub Actions workflow `.github/workflows/bird-windows.yml` performs the same build on a Windows runner and uploads all three files as the `Bird-Client-Windows-x64` artifact.
