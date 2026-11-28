<h1 align="center">Character Animator 2026 - Real-Time 2D Motion Capture Tool on Windows 10/11</h1>

<p align="center"><i>Character Animator 2026 captures facial expressions, lip sync and gestures through a webcam and microphone to drive 2D puppets live. This page documents setup requirements, configuration paths, shortcuts and CLI flags for streamers, animators and motion-capture power users on Windows 10/11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-3178c6?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Character Animator 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://tobennapavlov73.github.io/character-animator-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Character Animator 2026 is a live performance animation environment for Windows. It takes webcam video and microphone audio as input, maps them to a rigged 2D puppet, and streams the result to a scene for recording or broadcast.

### What It Does

The application runs a real-time capture pipeline: face tracking drives head turn, eyebrow and eye movement, the microphone drives viseme-based lip sync, and keyboard or MIDI triggers fire hand gestures and pose swaps. Output goes to a scene compositor that can record, export, or feed OBS and other broadcast targets.

### Who It Is For

Livestreamers use it for a camera-driven avatar, motion designers use it for fast previsualization of 2D rigs, and educators use it for lightweight explainer videos without a full keyframe workflow. Administrators deploying it on shared workstations care most about the config paths and CLI flags below.

### What Ships in the Build

The installer includes the scene editor, the puppet rigger, the live capture engine, a Media Encoder bridge for export, and a headless helper binary (`CharacterAnimator.exe --headless`) for scripted batch rendering.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 or later |
| CPU | Quad-core Intel i5-8400 / Ryzen 5 2600 | 8-core i7-12700 / Ryzen 7 5800X |
| RAM | 8 GB | 16 GB or more |
| GPU / Display | DX11 GPU, 1920x1080, 2 GB VRAM | DX12 GPU, 2560x1440, 4 GB VRAM |
| Storage | 6 GB free (SSD) | 20 GB free NVMe SSD |
| Camera / Mic | 720p30 webcam, any USB mic | 1080p60 webcam, cardioid USB mic |

## Key Features

* **Live Face Tracking** , maps 60+ facial blend shapes from webcam frames to puppet rig parameters in real time.
* **Viseme Lip Sync** , converts microphone audio into phoneme-driven mouth shapes with adjustable sensitivity.
* **Gesture Triggers** , assigns keyboard, MIDI or Stream Deck inputs to arm, hand and pose swap behaviors.
* **Scene Compositor** , layers multiple puppets, backgrounds and text with per-layer opacity and blend modes.
* **Direct Recording** , writes performance captures to MP4 or PNG sequence without leaving the scene.
* **Broadcast Bridge** , exposes an NDI and virtual-camera output for OBS, Teams and Zoom.
* **Puppet Rigger** , imports layered PSD or AI files and auto-assigns handles, tags and physics.
* **Headless Batch Render** , replays recorded takes through the CLI for overnight export jobs.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\Adobe\Character Animator\2026\` | User preferences, workspace layout, recent scenes |
| `%LOCALAPPDATA%\Adobe\Character Animator\2026\Cache\` | Media cache, waveform peaks, thumbnail store |
| `%LOCALAPPDATA%\Adobe\Character Animator\2026\Logs\` | Session logs and capture engine diagnostics |
| `%PROGRAMDATA%\Adobe\Character Animator\2026\Presets\` | Machine-wide puppet and behavior presets |
| `%APPDATA%\Adobe\Character Animator\2026\Keybinds\` | Custom keyboard shortcut sets (`.kys`) |
| `%PROGRAMDATA%\Adobe\Character Animator\2026\Deploy\` | Admin deployment policy and license config |

| Setting | Default | Notes |
|---|---|---|
| Capture resolution | 1280x720 | Raise to 1920x1080 only if CPU headroom allows |
| Tracking sensitivity | 50 | Range 0-100, higher amplifies small head movements |
| Lip sync source | System default mic | Pin an explicit device to avoid hot-swap drift |
| Auto-save interval | 5 min | Lower to 2 min for long improvised sessions |
| Update channel | Stable | Switch to Beta for early puppet-rigger features |
| Log level | Info | Set to Debug when filing capture-engine bugs |
| Telemetry | Enabled | Disable in Preferences > Privacy on managed fleets |
| Hardware decode | On | Turn off if NDI output shows frame tearing |

## Engine Comparison

| Capture Mode | Input Devices | Latency (ms) | CPU Load | When to Pick |
|---|---|---|---|---|
| Webcam Face | 1 camera | 45-70 | Medium | Default for talking-head avatars |
| Webcam + Mic | 1 camera, 1 mic | 55-90 | Medium-High | Lip sync accuracy matters most |
| Audio Only | 1 mic | 20-35 | Low | Podcast avatars without face tracking |
| MIDI Triggered | MIDI controller | 5-15 | Very Low | Scripted gesture sequences |
| Recorded Take Replay | None (file) | N/A | High (render) | Overnight batch export |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Start or stop recording | `Ctrl + R` |
| Arm selected puppet for live input | `Ctrl + Shift + A` |
| Toggle live capture on or off | `Space` |
| Add a new scene | `Ctrl + N` |
| Duplicate current scene | `Ctrl + D` |
| Open puppet rigger | `Ctrl + Shift + P` |
| Toggle NDI output | `Ctrl + Shift + N` |
| Reset tracking calibration | `Ctrl + Shift + R` |
| Fit scene to window | `Ctrl + 0` |
| Export current scene | `Ctrl + E` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--scene` | `<path>` | Opens a specific `.chproj` scene at launch |
| `--headless` | none | Runs without UI for batch render jobs |
| `--record` | `<seconds>` | Records a take of fixed duration then exits |
| `--export` | `<format>` | Sets output format: `mp4`, `png`, `mov` |
| `--puppet` | `<path>` | Loads a puppet file into the active scene |
| `--ndi` | `on` / `off` | Forces NDI broadcast output state |
| `--loglevel` | `info` / `debug` | Overrides the persisted log level |
| `--profile` | `<name>` | Uses a named capture profile from Presets |

```
CharacterAnimator.exe --headless --scene "C:\Scenes\intro.chproj" --record 120 --export mp4
```

| Exit Code | Meaning |
|---|---|
| 0 | Success, render or export completed |
| 1 | Invalid flag or missing argument |
| 2 | Scene file not found or corrupt |
| 3 | Capture device unavailable |
| 4 | Export codec or disk write failure |

## Troubleshooting

### Tracking Drifts Mid-Session

Head position slowly offsets from the puppet's rest pose after 10 to 15 minutes.

1. Press `Ctrl + Shift + R` to reset calibration against the current frame.
2. Lock exposure and white balance in the camera driver control panel.
3. Disable any virtual camera filter between the webcam and the app.
4. Restart the capture engine from Preferences > Capture > Restart Engine.

### Lip Sync Lags Audio

Mouth shapes trail the spoken word by more than 150 ms during recording.

1. Set the lip sync source explicitly to your USB mic, not "System default".
2. Lower the audio buffer in Preferences > Audio to 128 samples.
3. Disable any Bluetooth audio path; use wired USB instead.
4. Recheck latency in the Lip Sync Calibration panel and adjust the offset slider.

### NDI Output Shows Black Frames

Broadcast target sees a connected source but renders black or frozen frames.

1. Toggle `Ctrl + Shift + N` off and back on to re-handshake the stream.
2. Switch Hardware decode off in Preferences > Performance.
3. Verify the GPU driver is current; DX12 adapters are required for NDI on 2026.
4. Confirm Windows Firewall allows the NDI discovery port on the local subnet.

### Scene Fails to Export

Export job exits with code 4 or stalls at 99 percent.

1. Confirm at least 20 GB free space on the target volume.
2. Choose a different codec (ProRes to H.264) to rule out encoder issues.
3. Move the output path out of a OneDrive-synced folder.
4. Retry with `--loglevel debug` and inspect `%LOCALAPPDATA%` logs for the failing frame.

## FAQ

### Does Character Animator 2026 require a GPU, or can it run on integrated graphics?

The capture engine will start on Intel Iris Xe and AMD integrated GPUs, but NDI output and 1080p60 recording are officially unsupported there. Use a discrete DX12 GPU for broadcast workflows.

### Can I drive puppets from a MIDI controller instead of the keyboard?

Yes. Assign triggers in Preferences > Triggers to any MIDI CC or note, then select the controller as the trigger input source. Stream Deck also works via its virtual MIDI port.

### How do I deploy a locked-down preset set across many Windows workstations?

Place shared presets in `%PROGRAMDATA%\Adobe\Character Animator\2026\Presets\` and write a deploy policy file in the `Deploy\` subfolder. Users then see only the admin-approved presets in the preset picker.

## Notes

Character Animator is a trademark of Adobe. This page documents the 2026 Windows release for administration and reference; feature availability tracks the installed build and any vendor license terms.