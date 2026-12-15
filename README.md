<h1 align="center">Soundiron Emotional Piano - Felt Grand Sample Library on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ffa500?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><i>Soundiron Emotional Piano - felt piano sample library, Kontakt piano patches, grand piano presets, Windows VST instruments</i></p>

<p align="center"><img src="./assets/cover.png" alt="Soundiron Emotional Piano on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Click to Install</h2>
​
<p align="center">
  <a href="https://pramodchavez6.github.io/soundiron-emotional-piano/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a velocity curve editor to the Settings panel with four curve presets and a save option for custom shapes.
* Fixed a note-off bug that left the felt damper layer ringing after fast repeated strikes in the low register.
* Improved mapping load time for the full patch set by roughly 30 percent on machines with the library on an SSD.
* Removed the legacy 16-bit sample folder from the default installation to reduce disk footprint.
* Updated the bundled Kontakt snapshot files to the current format so patches open without a conversion prompt.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 3.4.0 | 2026-02-18 | Velocity curve editor, damper note-off fix, faster mapping load |
| 3.3.2 | 2025-11-04 | Snapshot format update, low-register tuning correction, installer cleanup |
| 3.3.1 | 2025-08-21 | Mic blend recall fix, reduced RAM footprint, revised pedal noise layer |
| 3.3.0 | 2025-05-09 | New soft-hammer patch, resonance control, rebalanced release tails |
| 3.2.4 | 2025-02-27 | Fixed stuck sustain on MIDI CC 64, corrected sample path on drive letters |

## Core features

* Samples a felt-damper grand piano across multiple dynamic layers and round robins.
* Maps each recorded note into playable Kontakt patches with consistent key ranges.
* Includes separate patches for soft, medium, and resonant playing styles.
* Provides per-note release samples and pedal noise layers for damper behavior.
* Offers adjustable mic positions with individual level and pan controls.
* Supports MIDI CC mapping for sustain, soft pedal, and expression.
* Ships with Kontakt snapshots that recall patch settings without manual setup.
* Runs as a VST3 or standalone instrument on Windows 10 and 11.

## Migration from previous versions

Version 3.4.0 keeps the same sample folder structure as 3.3.x, so existing libraries do not need to be re-downloaded. The legacy 16-bit sample folder is no longer installed by default, and any custom velocity curves saved in 3.3.x are not carried forward because the curve format changed. Snapshots created before 3.3.2 will prompt for conversion the first time they are opened.

Before upgrading, back up your Kontakt snapshots folder and note any custom mic blend settings you want to keep. Run the 3.4.0 installer over the existing installation, then reopen each patch and re-save your snapshots. If you rely on the 16-bit samples, copy that folder out of the old install directory before running the installer.

## FAQ

### Does the library require a specific Kontakt version?

Patches are built for Kontakt 7.6 and later. Older Kontakt versions will load the samples but may not display the updated snapshot format correctly.

### Can I move the sample folder to another drive after installing?

Yes. Use the Library settings in Kontakt to point at the new location, then restart your host so the mapping files resolve. Avoid moving individual subfolders out of the library root.

### Why does the low register sound different after updating?

Version 3.3.2 corrected a tuning offset in the lowest octave and rebalanced the release tails. The change is intentional and matches the original recorded source.

### Are the mic position settings stored per patch or globally?

Mic levels and pan are saved per snapshot, so each patch can keep its own blend. Global output level is controlled in Kontakt, not in the library panel.

## Notes

Kontakt is a trademark of Native Instruments. Soundiron Emotional Piano is a product of Soundiron. Windows is a trademark of Microsoft. Sample content and patch names belong to their respective owners.

<!-- m:99d5deeccc -->

