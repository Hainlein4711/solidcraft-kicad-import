# KiCad PCB Importer for SolidCraft

![KiCad PCB Importer overview](images/workshop-card.png)

Open KiCad `.kicad_pcb` circuit board files directly in [SolidCraft](https://solidcraft.io/) as native parametric 3D designs (`craft:plugin@0.2.0`). Built in clean-room Rust/WebAssembly from the public `.kicad_pcb` text format, the importer converts your `Edge.Cuts` board outline, mounting and through-hole drills, and 3D component keep-outs so you can design custom enclosures, brackets, and mounts around real PCBs.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open **[KiCad PCB Importer on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/kicad-import)** and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-kicad-import
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## What is imported

- **Board outline (`Edge.Cuts`):** `gr_line`, `gr_rect`, `gr_circle`, `gr_arc` (KiCad 5/6/7/8), `gr_poly`, and footprint-level `Edge.Cuts` graphics, extruded to the board thickness (`(general (thickness ...))` or custom).
- **Drill holes:** Non-plated mounting holes (`np_thru_hole`) and plated through-holes (`thru_hole`) filtered by minimum diameter (`mounting`, `npth`, `all`, or `none`).
- **3D component keep-outs:** Axis-aligned keep-out blocks derived from `F.CrtYd`/`B.CrtYd` (or `F.Fab`/pads) on top and bottom sides, with optional XY clearance and connector-only filtering.
- **Origin & solder mask:** Align the board's bottom-left corner or center to `(0, 0, 0)` and pick Green, Matte Black, Blue, Red, White, or Purple.

| ESP32 Dev Board (courtyards + mounting holes) | Rounded PCB with cutouts & bottom components |
|---|---|
| ![ESP32 board](images/esp32-board.png) | ![Rounded PCB](images/rounded-arcs.png) |

## Works well with

- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Size a 2-piece screw, snap-fit, or DIN-rail enclosure directly around your imported `.kicad_pcb` board.
- **[FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts)** — Cut matching USB-C, RJ45, or switch panel openings and add PCB snap clips aligned to your connectors.
- **[Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts)** — Combine custom imported boards with standard fans, displays, batteries, and NEMA steppers.
- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Add heat-set inserts, check clearances, and verify printability before exporting.

## Feedback

Found a `.kicad_pcb` construct that didn't import cleanly? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/kicad-import) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-kicad-import/issues). Every comment is read and answered.

## In SolidCraft

![KiCad PCB Importer in SolidCraft](images/in-app.png)

## Build & Test

```sh
./build.sh
```

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

KiCad PCB Importer is free and open-source (`MIT OR Apache-2.0`).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
