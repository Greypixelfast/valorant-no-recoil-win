<h1 align="center">Valorant No Recoil - Spray Pattern Trainer and Recoil Control Utility for Windows 10/11</h1>

<p align="center"><i>A Windows utility that applies per-weapon recoil compensation profiles to mouse input while Valorant is the active window. It ships with presets for the Phantom, Vandal, Spectre, and Bulldog, and exposes a tray control for toggling profiles at runtime.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0969da?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Valorant No Recoil on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://greypixelfast.github.io/valorant-no-recoil-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Valorant No Recoil is a Windows application that reads a recoil compensation curve for a selected weapon and applies a matching inverse mouse movement while a Valorant match is running. The Windows build bundles the profile set, a tray controller, a hotkey binder, and a game-detection service that activates or suspends compensation based on the foreground process. All profile data is stored locally; the app does not contact a remote server at runtime.

The client installs as a per-user application under `%LOCALAPPDATA%`, registers a startup entry through the `Run` key in `HKCU`, and uses the Windows raw input API to inject movement deltas below the cursor layer. Detection is handled by comparing the foreground window's process name against a list the user can edit; profile selection, hotkey binding, and per-weapon sensitivity scaling are decisions the user makes, while the curve tables and the injection timing are fixed by the build.

## Capabilities

* Installs a per-user background service that polls the foreground window's process name every 250 ms and suspends output when Valorant is not focused.
* Registers global hotkeys through `RegisterHotKey` for profile cycling, master toggle, and temporary suppression.
* Applies recoil curves as raw mouse input deltas using `SendInput` with the `MOUSEEVENTF_MOVE` flag.
* Stores per-weapon curve tables in a local JSON file that the tray menu reloads without restarting the service.
* Adds a notification-area icon with a right-click menu for profile selection, hotkey rebinding, and log access.
* Writes a rolling session log to `%LOCALAPPDATA%` capped at 5 MB with one backup file.
* Exposes a sensitivity scaling factor per profile to compensate for differing in-game DPI settings.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 8 GB |
| GPU or network | Integrated graphics, 1080p desktop | Discrete GPU, 1440p desktop |
| Storage | 120 MB free | 250 MB free |
| Game client | Valorant with raw input enabled | Valorant with raw input enabled and Vanguard running |

## Mode Comparison

| Mode | Activation trigger | Injection rate | Latency added | CPU load | Best for |
|---|---|---|---|---|---|
| Hold | Bound mouse button held | 125 Hz | Under 1 ms | Under 1 percent | Controlled burst fire |
| Toggle | Hotkey press toggles state | 125 Hz | Under 1 ms | Under 1 percent | Long spray transfers |
| Per-shot | Fires on each detected click | 1000 Hz | 1 to 2 ms | 1 to 3 percent | Tap firing and single-shot weapons |
| Off | Tray toggle or game unfocused | None | 0 ms | 0 percent | Menu navigation and practice range |

Pick Hold when you want compensation only during a deliberate spray, and Per-shot when the profile needs to track individual clicks rather than a continuous curve. Toggle suits players who reconfigure between rounds, while Off remains the safe default outside a match.

## Configuration Reference

Config, cache, and logs live in the following locations.

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\ValorantNoRecoil\config.json` | Active profile, hotkey bindings, sensitivity scale |
| `%LOCALAPPDATA%\ValorantNoRecoil\profiles\` | Per-weapon recoil curve tables (JSON) |
| `%LOCALAPPDATA%\ValorantNoRecoil\logs\session.log` | Rolling session log, 5 MB cap with one backup |
| `%APPDATA%\ValorantNoRecoil\settings.ini` | Tray menu state and window position |
| `%PROGRAMDATA%\ValorantNoRecoil\detection.txt` | Foreground process names used for game detection |
| `%LOCALAPPDATA%\ValorantNoRecoil\cache\` | Parsed curve cache, rebuilt on profile edit |

## Everyday Usage

* Launch the tray icon and pick Phantom or Vandal from the profile submenu before queueing.
* Press the default toggle hotkey to enable compensation once the buy phase begins.
* Open Settings, rebind the cycle hotkey, and assign a separate key for temporary suppression.
* Edit `detection.txt` to add the executable name of a practice tool you want treated as an active window.

## FAQ

### Does compensation run while the game is minimized or in the lobby?
No. The detection service checks the foreground process name and suspends output whenever Valorant is not the active window, including the lobby and the buy phase UI.

### Can I create my own recoil curve for a weapon that ships without a preset?
Yes. Add a JSON file to the `profiles` folder using the same schema as the bundled presets and reload from the tray menu; the client validates the curve before listing it.

### What happens if Vanguard blocks the input injection?
The client detects a rejected `SendInput` call, disables the active profile, writes an entry to the session log, and shows a tray notification. Compensation resumes only after you re-enable it manually.

### Does the utility modify Valorant's game files or memory?
No. It operates on mouse input outside the game process and does not read or write game files, memory, or network traffic.

## Notes

Valorant, Phantom, Vandal, Spectre, Bulldog, and Vanguard are trademarks of Riot Games, Inc. This utility is not affiliated with or endorsed by Riot Games. Use of input-modifying software may violate the game's terms of service; check the current policy before running it.