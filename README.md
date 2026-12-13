<h1 align="center">Chyron Lyric - Live Broadcast Graphics and Lyric Playout for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-4c9a2a?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>Chyron Lyric - broadcast graphics, lyric display, template layouts, clip playout, live production</i></p>

<p align="center"><img src="./assets/cover.png" alt="Chyron Lyric on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Launch the Installer</h2>

<p align="center">
  <a href="https://julie-kowalski.github.io/chyron-lyric/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Chyron Lyric

Chyron Lyric is a broadcast graphics and lyric display application from Chyron for live production environments on Windows. It renders text in real time, drives template-based layouts, and integrates clip playout with on-air graphics workflows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, version 21H2) | Windows 11 (64-bit, 23H2 or later) |
| CPU | Quad-core 2.5 GHz | 8-core 3.5 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 2 GB VRAM | Discrete GPU, 4 GB VRAM or more |
| Storage | 20 GB free on SSD | 100 GB free NVMe SSD |
| Output | Single 1080i output | Dual 1080p or UHD fill/key outputs |

## Recipes

### Recipe 1: Create a lower-third from a template

Build a reusable lower-third that pulls name and title from a data field.

1. Open the Template Library and click New Template.
2. Drag a text object onto the canvas and set its font, size, and safe-area position.
3. Bind the text object to a data field such as Name and Duplicate it for Title.
4. Save the template as a .lyr file in your project templates folder.

**Gotcha:** Bound fields stay blank on air until the data source is connected in the Data tab.

### Recipe 2: Play out a lyric sequence in sync with a track

Display timed lyric lines that advance with an audio cue.

1. Import the audio file into the Playlist and add a Lyric track beneath it.
2. Paste each lyric line into a cue and set its in and out timecode.
3. Choose the lyric display preset and confirm the active output device.
4. Press Take to start playback and watch the cue lines advance on the program monitor.

**Gotcha:** Timecodes set against a different frame rate will drift, so match the project rate to the audio source before timing cues.

### Recipe 3: Trigger a graphic from an external control surface

Map a key or button so an operator can fire a graphic instantly.

1. Open Preferences and go to the Control Mapping panel.
2. Select the graphic or macro you want to trigger from the object list.
3. Click Learn and press the button on your control surface or keyboard.
4. Save the mapping and test it from the Live panel.
​
**Gotcha:** Mappings are stored per user profile, so copy the profile when moving to another operator station.

### Recipe 4: Integrate clip playout with a graphics layer

Run a video clip behind an on-air text overlay.

1. Add the clip to the Clips bin and set its in and out points.
2. Create a channel for the clip and one for the graphics layer above it.
3. Assign the overlay template to the graphics channel and position it in the safe area.
4. Use the composite preview to confirm layering, then take both channels live.

**Gotcha:** Clips with a different resolution than the project are letterboxed unless you enable scale-to-fill per clip.

### Recipe 5: Update on-air text from a live data feed

Feed scores or ticker values into a running graphic without going off air.

1. Open the Data tab and add a new source, then point it at your feed endpoint.
2. Map incoming fields to the text objects in your ticker or score template.
3. Enable Auto Update and set a refresh interval.
4. Watch the Program monitor to confirm values change while the graphic stays live.

**Gotcha:** Unescaped characters in a feed value can break rendering, so validate the source string format first.

### Recipe 6: Export a show for a second playback machine

Package a project so it opens cleanly on another Windows workstation.

1. Choose File > Export Project and select the option to include linked media.
2. Pick a destination folder and confirm the media relink paths.
3. Copy the exported folder to the target machine and open the project file there.
4. Recheck output device and control mappings in Preferences on the new machine.

**Gotcha:** Fonts are not bundled by default, so install any custom typefaces on the target system before going live.

## FAQ

### Can Chyron Lyric run multiple independent output channels at once?
​
Yes. Each channel can carry its own graphics or clip layer, and you assign them to physical outputs in the Output settings.

### What file types does Chyron Lyric use for templates and projects?

Templates are saved as .lyr files, and project files reference linked media by path, so keep media on a stable drive letter or relink after moving.

### Does Chyron Lyric support key and fill output for a switcher?

Yes. Configure a fill and key pair in the Output panel and route them to the matching capture device for downstream keying.

### Can I script graphic changes from an external automation system?

Chyron Lyric accepts external triggers through its control interface, and macros can chain multiple graphic actions into a single command.

## Notes

Chyron Lyric is a product of Chyron. Windows is a trademark of Microsoft Corporation. Feature names and file formats referenced here belong to their respective owners and are used for identification only.

<!-- m:b279772431 -->
