<h1 align="center">Motu Machfive 3 - Sample Library Streaming and Shaping on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-e11d48?style=flat" alt="Version 2026"></p>
​
<p align="center"><i>Motu Machfive 3 - sampler workstation, time-stretching, pitch shifting, sample library streaming</i></p>

<p align="center"><img src="./assets/cover.png" alt="Motu Machfive 3 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://bmorgan2006.github.io/motu-machfive-3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added elastic audio preview inside the Browser pane so stretched loops audition before loading.
* Fixed a crash when mounting library volumes over 4 TB in the Disk Streaming preferences.
* Improved disk-streaming throughput for multi-gigabyte instruments, cutting load times by roughly 30 percent.
* Removed the legacy 32-bit plug-in wrapper from the installer; only 64-bit VST3 and AAX builds ship now.
* Updated the bundled UVI Engine runtime to the latest maintenance build for Windows 11 24H2 compatibility.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 3.2.4 | 2026-02-18 | Elastic audio preview, streaming speedup, 64-bit only installer |
| 3.2.3 | 2025-11-06 | Fixed pitch-shift drift, improved loop point editor, new preset browser filters |
| 3.2.2 | 2025-08-21 | Disk streaming cache fix, corrected MIDI CC learn mapping, installer cleanup |
| 3.2.1 | 2025-05-14 | Added VST3 sidechain routing, fixed multi-output channels, faster library indexing |
| 3.2.0 | 2025-02-27 | New time-stretch engine, redesigned mapping editor, expanded sample rate support |

## Core features

* Streams multi-gigabyte sample libraries from disk with a configurable RAM cache.
* Applies real-time time-stretching and pitch shifting per part and per keygroup.
* Maps samples across key ranges, velocity layers, and round-robin groups in the Mapping Editor.
* Loads and saves UVI, EXS24, Kontakt, and SFZ sample formats through the Converter.
* Hosts as a 64-bit VST3 or AAX instrument inside Windows DAWs.
* Routes up to 16 stereo outputs with independent level and pan controls.
* Records and edits MIDI performances in the built-in Part sequencer.

## Migration from previous versions

Version 3.2 drops the 32-bit plug-in wrapper, so projects referencing the 32-bit VST2 build will need each instance replaced with the 64-bit VST3 equivalent. Library paths and preset folders are unchanged, but the Disk Streaming cache now lives under `%APPDATA%\Motu\MachFive3\Cache` instead of the old ProgramData location.

Before upgrading, close any host DAW and copy your current `MachFive3 Prefs` folder to a backup location. Run the 3.2.4 installer, then open Preferences and use Import Legacy Settings to pull forward your library roots, key mappings, and MIDI assignments. Rescan libraries once after the import so the new indexer rebuilds the database.

## FAQ

### Does Machfive 3 still open libraries converted under version 2?

Yes. Legacy UVI and EXS24 conversions created in version 2 load directly, and the Converter keeps a version tag so you can re-save them in the current format when you edit mappings.

### Can I run Machfive 3 alongside an older version on the same machine?

The 64-bit plug-in installs to a separate VST3 folder, so both can coexist. Point your DAW at the new path and keep the old build for projects that still reference it.

### What happens to my Disk Streaming cache after an update?
​
The cache is rebuilt automatically on first launch after an upgrade. Large libraries will re-index once, which takes a few minutes per volume; subsequent launches reuse the new cache.

### How do I move a library to a different drive?

Use Library Settings to relocate the root folder, then let Machfive 3 rescan. Sample references inside presets are stored relative to the library root, so mappings survive the move without edits.
​
## Notes

Motu and Machfive are trademarks of Mark of the Unicorn, Inc. This page documents version 3.2.4 for Windows 10 and 11 and is not affiliated with or endorsed by the vendor. Feature and version details are provided for reference and may differ from the official release.

<!-- m:caaf7ce1bd -->
