<h1 align="center">Spitfire Audio Symphonic Woodwinds - Orchestral Sample Library on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-06b6d4?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Spitfire Audio Symphonic Woodwinds - woodwind sample library, orchestral articulations, film scoring tools, game composer instruments</i></p>

<p align="center"><img src="./assets/cover.png" alt="Spitfire Audio Symphonic Woodwinds on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://arjunpillai22.github.io/spitfire-audio-symphonic-woodwinds/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a dedicated Bass Clarinet articulation set with three dynamic layers recorded in the same hall as the existing clarinet section.
* Fixed an issue where legato transitions on Flute Ensemble could drop the first note after a host buffer resize in Cubase and Nuendo.
* Improved memory footprint during multi-mic loading by deferring unused microphone positions until they are enabled in the plugin panel.
* Removed the legacy 32-bit VST2 wrapper from the installer, leaving VST3 and AAX as the supported plugin formats.
* Updated the library to Kontakt 7.10.5, including revised time-stretching behavior for the short articulation round robins.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Bass Clarinet articulations, memory deferral, VST3 and AAX only, Kontakt 7.10.5 |
| 2026.1 | 2026-01-09 | Flute legato fix, revised mic mixer panel, faster library scan |
| 2025.4 | 2025-11-21 | Oboe dynamics rebalanced, new hall impulse for close mics, installer cleanup |
| 2025.3 | 2025-09-30 | Bassoon staccato round robins, pitch correction pass, snapshot recall fix |
| 2025.2 | 2025-07-15 | English Horn legato rework, reduced disk usage, Windows 11 taskbar fix |

## Core features

* Records full woodwind sections including flutes, oboes, clarinets, bassoons, and English horn with matched articulation sets.
* Provides short, long, legato, and dynamic articulations per section, switchable from the articulation panel or via keyswitch.
* Includes multiple microphone positions with independent level, pan, and width controls per position.
* Ships as a Kontakt library with VST3 and AAX plugin formats for use in major Windows DAWs.
* Supports round robin and velocity layering across all recorded dynamic levels.
* Offers articulation keyswitching and CC-based articulation changes configurable per instance.
* Stores per-project mixer and articulation snapshots that reload with the host session.

## Migration from previous versions

Version 2026.2 drops the 32-bit VST2 wrapper entirely, so projects that still reference the VST2 plugin will need their instrument slots reassigned to the VST3 version after opening. Articulation snapshots saved under 2025.x remain readable, but the legacy microphone mixer state is migrated into the new per-position panel format on first load, which means any custom mic balance should be rechecked before rendering. Library content paths are unchanged, so existing sample folders do not need to be moved.

Before upgrading, back up your snapshot folder under `Documents\Spitfire Audio\Symphonic Woodwinds\Snapshots` and export any custom articulation maps from the plugin panel. Run the new installer, let it replace the VST2 wrapper, then reopen each project and confirm the plugin slot points to the VST3 build. Rescan the library inside Kontakt if the sample paths are not picked up automatically.

## FAQ

### Does Symphonic Woodwinds require a paid Kontakt license?
​
The library runs in the free Kontakt Player, so no full Kontakt license is needed to load and play the instruments. Full Kontakt is only required if you want to edit the underlying sample mappings.
​
### Can I load only the clarinet section without the rest of the library?
​
Yes. Each section is a separate instrument patch in the library browser, so you can load clarinets alone and leave the remaining sections unloaded to save memory.

### How many microphone positions are included per section?

Each section ships with close, tree, and ambient positions recorded in the same scoring stage. Close positions can be disabled individually to reduce RAM and disk streaming load.

### Does the library support articulation changes over MIDI CC?

Yes. The articulation panel lets you assign any MIDI CC to switch articulations, in addition to the default keyswitch mapping.
​
## Notes

Spitfire Audio and Symphonic Woodwinds are trademarks of Spitfire Audio Holdings Ltd. Kontakt is a trademark of Native Instruments GmbH. Windows is a trademark of Microsoft Corporation. This page is an independent release-notes reference and is not affiliated with or endorsed by any of these companies.

<!-- m:420af6869a -->
