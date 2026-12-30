# Bird Client • launcher update

Extract one archive into a fresh directory. Both contain the project, build scripts, and source. The compact edition omits four large JARs. Build-Bird.cmd restores them using the pinned download URLs, verifies their SHA-512 digests, then applies the Bird resources. The full archive already contains these inputs. Internet is still needed for build dependencies and the first launch of a profile.

On Windows x64 install the prerequisites from README.md, Python 3.10 or newer and WiX Toolset v3. Run Build-Bird.cmd from the folder with Cargo.toml and open the new dist/Bird.exe. The ZIP is source code, not a prebuilt Windows executable.

## Managed profiles

The verified pairs cover Fabric 1.21.1, 1.21.11, 26.1.2, 26.2, 26.3, and the bundled 26.4 line, plus Ornithe 1.8.9. No cross-loader fallback is attempted. The version catalog decides which mods exist for each profile. The launcher requests all catalog mods by default, including those from optional categories. Optional non-mod content keeps its original defaults. Ordinary per-mod disable choices are respected. BirdPlus and BirdConfig are managed under Mods → Advanced. Their upstream IDs remain intact for mod compatibility.

Back up instances before migration. Startup and Play check the managed pair. Supported custom packs also receive bundled mods. An existing custom mod can conflict with a bundled one. Test a copy before playing on a server with restrictions. Conflicting upstream JARs in the active folder are parked in .bird-disabled-* directories. The first download may take some time. Reopen a profile after sync to refresh its mod list.

## Verification

Try removing BirdPlus or renaming birdconfig.jar to birdconfig.jar.disabled while Minecraft is closed. Play should restore both and preserve unrelated disabled mods. Check for duplicate mod IDs, load a test world, then verify your pack, settings, and friends connection. All builds are unsigned. No account data is included.

## Imported profile settings

Import the original .mrpack into a new instance to read its saved settings. Keep the old instance until you have checked the new one. This update reads Bird and OneClient profile metadata, project overrides, disabled hashes, .jar.disabled entries and per-file disabled flags. Mods explicitly switched off in the profile stay off during bundled mod checks. You can turn them back on in Mods. BirdPlus and BirdConfig remain managed. A pack that omits a mod without recording its state does not tell Bird whether that mod was disabled. Existing imports are not automatically re-imported.
