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

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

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
