<h1 align="center">Cadence Allegro - PCB Layout and Routing Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-2ea44f?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><i>Cadence Allegro - PCB design, multilayer routing, constraint manager, manufacturing output</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cadence Allegro on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Download Button</h2>

<p align="center">
  <a href="https://herrerajoan268.github.io/cadence-allegro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Cadence Allegro

Cadence Allegro is a printed circuit board design and layout suite from Cadence Design Systems, aimed at engineering teams building multilayer boards. It covers schematic-to-layout handoff, constraint-driven placement, interactive routing, and fabrication and assembly output generation on Windows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2 or later) |
| CPU | 4-core x86-64, 2.5 GHz | 8-core x86-64, 3.5 GHz or faster |
| RAM | 16 GB | 32 GB or more for dense multilayer boards |
| GPU | DirectX 11 capable, 2 GB VRAM | Discrete GPU, 4 GB VRAM, OpenGL 4.x drivers |
| Storage | 20 GB free SSD space | 50 GB free NVMe SSD |
| License | Cadence account with named-user entitlement | Network license server for team deployment |

## Recipes

### Recipe 1: Import a netlist from OrCAD Capture

Bring schematic connectivity into a board file so placement can begin.

1. Open your `.brd` file in Allegro PCB Editor.
2. Choose **File > Import > Logic** and set the import type to the Capture netlist format.
3. Browse to the netlist output folder and select the `.tel` or `.net` file.
4. Click **Import** and resolve any missing-footprint warnings in the log window.

**Gotcha:** A part whose footprint name in Capture does not match a padstack in your library path is silently skipped, so check the import log before placing.

### Recipe 2: Route a differential pair with the constraint-driven router

Fan out a matched pair from a connector to a transceiver while honoring impedance rules.

1. In **Setup > Constraints > Physical**, confirm the diff pair is assigned a net class with the target impedance.
2. Choose **Route > Connect**, then right-click and pick **Diff Pair** mode.
3. Click the first pad of the pair and drag toward the destination, letting the router maintain the gap.
4. Add a tuning segment with **Route > Delay Tune** to close the intra-pair skew.

**Gotcha:** Diff pairs only route together when both nets share a diff pair definition in the Constraint Manager, otherwise the router falls back to single-net mode.

### Recipe 3: Run a DRC batch against the constraint set

Verify spacing, width, and keepout compliance before releasing the design.

1. Open **Setup > Constraints > Modes** and confirm the design rule checks you need are enabled.
2. Choose **Tools > Design Rule Check** from the PCB Editor menu.
3. Select the rule categories, set the output report path, and click **Run**.
4. Review the generated `.drc` report and use **Display > Waive DRC** for intentional exceptions.

**Gotcha:** Disabled checks in the Modes dialog produce a clean report without warning, so confirm the enabled set matches your fab house rules.

### Recipe 4: Generate Gerber and drill output for fabrication

Produce the artwork package a board house needs for a multilayer build.

1. Open **Manufacture > Artwork** and select the film records for each copper and silkscreen layer.
2. Set the output format to RS-274X and confirm the units and zero suppression match the fab spec.
3. Run **Manufacture > NC > Drill Legend** and **NC Parameters** to write the Excellon drill file.
4. Click **Artwork > Create Artwork** and inspect the generated files in the output directory.

**Gotcha:** Film records reference layer names, so renaming a subclass after films are defined leaves that film empty in the output.

### Recipe 5: Create a custom padstack for a fine-pitch part

Build a padstack that matches a datasheet land pattern before placing the footprint.
​
1. Choose **Tools > Padstack > Padstack Editor** from the PCB Editor.
2. Set the pad geometry, drill size, and solder mask expansion on the design and mask tabs.
3. Assign the padstack name and save it into the library directory on your padpath.
4. Place or update the footprint symbol and verify the pad appears at the correct pitch.

**Gotcha:** If the padstack library directory is not listed in **Setup > User Preferences > Paths > padpath**, the footprint opens with missing pads.

### Recipe 6: Export a 3D STEP model for mechanical review

Hand the board outline and component heights to the mechanical team.

1. Choose **File > Export > STEP** in PCB Editor.
2. Select the board outline and the placed components to include, and set the height mapping source.
3. Pick the output STEP file path and confirm the units.
4. Open the result in a STEP viewer and check that connector heights match the mechanical drawing.

**Gotcha:** Components without a height value in their place bound export as flat outlines, so fill in heights before exporting.

## FAQ

### How does Allegro handle Xnet and series-terminated nets in constraints?

An Xnet is created when a passive component sits between two nets, and the Constraint Manager treats it as a routable connection. You define the Xnet in **Setup > Xnet** and then apply electrical constraints to it like any other net.
​
### What is the difference between the .brd and .mcm file types?
​
The `.brd` file is the board database holding placement, routing, and constraints. `.mcm` is used for multichip module designs and carries a different stackup model, so do not rename one to the other.

### How do I move a design between Allegro and another PCB tool?

Use **File > Export** for IDF, DXF, or IPC-2581 to move geometry and netlist data out. Import the same format on the other side, then re-verify constraints because most third-party formats do not carry rule definitions.

### Can two engineers work on the same board file at once?

Allegro supports team design through the design partition workflow, where the board is split into sections assigned to different engineers. Concurrent editing of the same file without partitioning is not supported and can corrupt the database.

## Notes

Cadence and Allegro are trademarks of Cadence Design Systems, Inc. Windows is a trademark of Microsoft Corporation. Feature names, menus, and file formats referenced here reflect the current Allegro release line and may differ across versions or licensing tiers.

<!-- m:2d4d15c0b1 -->

