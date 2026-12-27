# Lockdown Localization
Windows x64 fan-localization launcher for Blue Protocol: Star Resonance and Phantasy Star Online 2: New Genesis.

## Build
On Windows, install Rust (stable), the Visual Studio C++ Build Tools, Windows SDK, and .NET Framework 4.x. From this directory run:
```powershell
cargo test --locked
cargo build --release --locked
```
The build embeds the PSO2 patch engine from `backend/` and the launcher icon. Translation packages are downloaded separately from the project repository and verified with SHA-256. No commercial game binaries or translation dictionaries are bundled with the source.

## Compatibility
Blue Protocol Global and SEA (official standalone and Steam) are detected separately. SEA support is experimental for 1.0.47630.193, uses the English language slot, and only installs its own verified dictionary. Unknown original SEA dictionary hashes are rejected.

PSO2 support is experimental and uses ARKS Global Steam localization. The launcher asks for confirmation once per session when opening the PSO2 branch. The installed client must contain compatible ICE v4 resources and an Oodle decoder from the game. If absent, the user's original verified ARKS `oo2core_8_win64_.dll` can be placed next to the executable; it is not redistributed here. A compatible user-selected Cyrillic TTF/OTF is required. Restore earlier patches before installing. Login-menu coverage and compatibility with new client updates are not guaranteed. Backups and state are isolated by game installation.

Game names and artwork belong to their respective owners. This is an unofficial fan project.

## Interface
The glass dock and rain layer are rendered locally. The rain consists of translucent moving outlines, not a video and not a distortion of the image. BPSR plays the silent official background video from verified, resumable GitHub chunks cached locally; still images remain available offline or if playback is unsupported. Gallery controls select the static alternatives. Video and animation pause when minimized; game-switch transitions are preserved.
