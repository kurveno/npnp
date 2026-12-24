<h1 align="center">npnp (Normalize Pin Net Pad)</h1>

<div align="center">

[![release](https://img.shields.io/github/v/release/kurveno/npnp?display_name=tag)](https://github.com/kurveno/npnp/releases) [![crates.io](https://img.shields.io/crates/v/npnp)](https://crates.io/crates/npnp) [![license](https://img.shields.io/badge/license-Non--Commercial-blue)](LICENSE) [![CI](https://img.shields.io/github/actions/workflow/status/kurveno/npnp/ci.yml)](https://github.com/kurveno/npnp/actions/workflows/ci.yml) [![downloads](https://img.shields.io/github/downloads/kurveno/npnp/total)](https://github.com/kurveno/npnp/releases)

![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust&logoColor=white) ![CLI](https://img.shields.io/badge/UI-command%20line-4b5563) ![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-0078D6?logo=windows&logoColor=white) ![tokio](https://img.shields.io/badge/Async-tokio-14b8a6) ![reqwest](https://img.shields.io/badge/HTTP-reqwest-2ea44f)

</div>

<p align="center"><a href="README.en.md">English</a> | <a href="README.md">简体中文</a></p>

**npnp** is the command-line companion to [seex](https://github.com/kurveno/seex). Give it LCSC IDs to fetch parts from LCEDA / EasyEDA and build libraries for Altium Designer, KiCad or Cadence. You can also inspect and merge local libraries or export a BOM. It builds and runs independently of the seex desktop app.

> [!WARNING]
> Check symbol pins, pad numbers and dimensions, footprint orientation and 3D placement against the datasheet before using an export. Please [report problems](https://github.com/kurveno/npnp/issues/new) with the component ID, command, EDA version and a screenshot.

## ✨ Features & Workflow

<div align="center">
  <img src="imgs/workflow.svg" alt="npnp/seex workflow: LCSC part numbers → seex / npnp → KiCad, Altium, Cadence" width="900"/>
</div>

## 🚀 Quick start

Download a binary from [Releases](https://github.com/kurveno/npnp/releases) and put it on your `PATH`. Prebuilt packages are available for Windows x64 / ARM, Linux x64 / ARM, and Apple Silicon Macs (aarch64). You can also install the published crate with `cargo install npnp`. To use the features in this checkout, run `cargo build --release --locked` from the repository root. The binary is `target/release/npnp` or `target/release/npnp.exe` on Windows.

Search for a part and export it to KiCad. Run `npnp p` for more examples or `npnp kicad --help` for the full list of KiCad options.

```sh
npnp search C2040 --limit 5
npnp kicad C2040 -o example --name MyParts
npnp p
```

For batch exports, save these lines as `ids.txt`. Use a second file called `new_ids.txt` with additional IDs for the append examples.

```text
C2040
C25804
```

- `-i` extracts and deduplicates IDs from text. Batch exports and model downloads accept `-j 8` to set concurrency. The default is 4.
- `--language en` requests English metadata. `auto` (default) and `zh` use source metadata.
- Exports include all targets by default. For KiCad and Cadence, combine `--symbol`, `--footprint` and `--3d` to select a subset, or use `--full` for everything.
- Exporters keep the local coordinates of STEP models and use footprint rotations and offsets for placement. They try to remove EasyEDA logos by default. Use `--keep-model-logo` with `model` or any of the three EDA exporters to retain them.

## Altium Designer

```sh
npnp altium C2040 -o one_part --schlib --stroke-color 0B3868 --fill-color none
npnp altium -i ids.txt -o altium_libs --name MyParts -j 8
npnp altium -i new_ids.txt -o altium_libs --name MyParts --append
npnp altium -i ids.txt -o altium_parts --separate
```

The default produces both `.SchLib` and `.PcbLib`. Choose `--schlib` or `--pcblib` for just one. For a single part you can also pass a keyword and select a result with `--index`. Schematic stroke and fill default to `0B3868` and `FFFFE0`. Supply six hexadecimal RGB digits or use `--fill-color none` for transparent bodies.

A batch produces a merged library named after the input file stem. Set `--name` to override it or use `--separate` for per-part files. To append, use `-i` and `--append` and include the schematic library. You can omit `--name` when the directory holds a single unambiguous library set.

## KiCad

```sh
npnp kicad -i ids.txt -o kicad_libs --name MyParts
npnp kicad -i new_ids.txt -o kicad_libs --name MyParts --append
npnp kicad -i ids.txt -o project --name BoardParts --project-relative
```

A full export creates `MyParts.kicad_sym`, `MyParts.pretty/` and `MyParts.3dshapes/`. KiCad and Cadence default to the output directory name for the library. Single parts can be added directly to a KiCad library. Use `--append` for a batch targeting an existing library. Checkpoints skip completed IDs for the same library and targets even with `--force`.

For manual setup, add the symbol and footprint libraries in KiCad and set the `MyParts` path variable to the absolute path of `kicad_libs`. The default model reference is `${MyParts}/MyParts.3dshapes/…`. If the model directory is in your project root, use `--project-relative` for `${KIPRJMOD}` references.

For automatic setup, start KiCad once and close it. Register an existing set as shown below, or add `--register` to an export. Only explicit registration updates the newest local KiCad settings, including library tables and path variables.

```sh
npnp library register -i kicad_libs --name MyParts
```

## Cadence · OrCAD Capture / Allegro

```sh
npnp cadence -i ids.txt -o cadence_libs --name MyParts
npnp cadence -i new_ids.txt -o cadence_libs --name MyParts --append
```

The default source export runs without Cadence. Import `MyParts.xml` in Capture. Review and load `MyParts_allegro/MyParts.il` in Allegro to run the individual footprint scripts and build files. STEP models go in `MyParts_step/`. `--append` preserves existing packages with the same name. `--force` allows replacement.

On Windows with Cadence SPB installed, use `--native` to run local tools and build native libraries. npnp checks `CDSROOT` and standard installation directories, or you can supply the installation path.

```sh
npnp cadence -i ids.txt -o cadence_libs --name MyParts --native --cadence-root D:/Cadence/SPB_25.1
```

The default `MyParts_cadence/` directory contains `MyParts.olb`, `footprints/` (`.dra`, `.psm`, `.pad`) and `3d/`. Native builds merge into an existing Capture library by default. Use `--new-library` to create a separate one. Override paths with `--olb`, `--footprint-dir`, `--padstack-dir` and `--model-dir`. Relative paths start at `-o`. See `npnp cadence --help` for category placeholders and product selection.

## 🔎 Search, downloads and BOM

```sh
npnp search TYPE-C --limit 5
npnp source C2040 -o sources
npnp download-obj TYPE-C --index 1 -o obj
npnp model C2040 -o step_models
npnp model -i ids.txt -o models -j 8
npnp bom -i ids.txt -o bom.csv --language en
```

`source` saves upstream symbol and footprint JSON, `download-obj` downloads OBJ and MTL, and `model` downloads STEP files. `bom` writes one row per unique ID with quantity 1. Missing metadata keeps the ID and sets its status to `unavailable`. BOM and library reports accept `.csv` or `.md`. Use `--force` to overwrite a report.

## 🗂️ Local library management

```sh
npnp library list -i kicad_libs
npnp library inspect kicad_libs/MyParts.kicad_sym -o report.md
npnp library inspect altium_libs/MyParts.PcbLib
npnp merge -i altium_parts -o merged/MyParts
npnp merge -i kicad_libs -o merged/BoardParts
```

`list` scans up to three directories deep without changing files. `inspect` reads `.SchLib`, `.PcbLib`, `.kicad_sym` and `.kicad_mod`. `merge` combines local libraries offline. Keep KiCad and Altium inputs in separate directories. Give `-o` a base path without an extension. Both merge targets refuse existing outputs by default and accept `--force` for replacement.

To remove Altium or KiCad parts by ID or name, preview the selection and back up the library first. `--apply` edits the matching library set in place, including derived symbols and unused linked footprints and models. Empty Altium files may be deleted.

```sh
npnp library remove kicad_libs/MyParts.kicad_sym C2040
npnp library remove kicad_libs/MyParts.kicad_sym C2040 --apply
```

## 🧩 Export examples

<details>
  <summary>KiCad symbol and footprint examples</summary>

<table>
  <tr>
    <td><img src="imgs/showcase/kicad/sch_pcb/sch_pcb_1.png" alt="KiCad symbol and footprint example 1" width="280" /></td>
    <td><img src="imgs/showcase/kicad/sch_pcb/sch_pcb_2.png" alt="KiCad symbol and footprint example 2" width="280" /></td>
    <td><img src="imgs/showcase/kicad/sch_pcb/sch_pcb_3.png" alt="KiCad symbol and footprint example 3" width="280" /></td>
  </tr>
  <tr>
    <td><img src="imgs/showcase/kicad/sch_pcb/sch_pcb_4.png" alt="KiCad symbol and footprint example 4" width="280" /></td>
    <td><img src="imgs/showcase/kicad/sch_pcb/sch_pcb_5.png" alt="KiCad symbol and footprint example 5" width="280" /></td>
    <td><img src="imgs/showcase/kicad/sch_pcb/sch_pcb_6.png" alt="KiCad symbol and footprint example 6" width="280" /></td>
  </tr>
</table>

</details>

<details>
  <summary>KiCad 3D model examples</summary>

<table>
  <tr>
    <td><img src="imgs/showcase/kicad/3d_models/SOT-89-3.png" alt="SOT-89-3" width="280" /></td>
    <td><img src="imgs/showcase/kicad/3d_models/TSSOP-20.png" alt="TSSOP-20" width="280" /></td>
    <td><img src="imgs/showcase/kicad/3d_models/QFN-80.png" alt="QFN-80" width="280" /></td>
  </tr>
  <tr>
    <td><img src="imgs/showcase/kicad/3d_models/SOIC-8.png" alt="SOIC-8" width="280" /></td>
    <td><img src="imgs/showcase/kicad/3d_models/SOIC-14.png" alt="SOIC-14" width="280" /></td>
    <td><img src="imgs/showcase/kicad/3d_models/LQFP-48.png" alt="LQFP-48" width="280" /></td>
  </tr>
</table>

</details>

<details>
  <summary>Altium SCH + 3D model examples</summary>

<table>
  <tr>
    <td><img src="imgs/showcase/ad/sch_3d/2N2222AU.png" alt="2N2222AU" width="280" /></td>
    <td><img src="imgs/showcase/ad/sch_3d/CH32V003F4P6.png" alt="CH32V003F4P6" width="280" /></td>
    <td><img src="imgs/showcase/ad/sch_3d/ESP32-S31NRV16.png" alt="ESP32-S31NRV16" width="280" /></td>
  </tr>
  <tr>
    <td><img src="imgs/showcase/ad/sch_3d/NE555DR.png" alt="NE555DR" width="280" /></td>
    <td><img src="imgs/showcase/ad/sch_3d/SN74HC04DR.png" alt="SN74HC04DR" width="280" /></td>
    <td><img src="imgs/showcase/ad/sch_3d/STM32F103C8T6.png" alt="STM32F103C8T6" width="280" /></td>
  </tr>
</table>

</details>

<details>
  <summary>Altium PCB examples</summary>

<table>
  <tr>
    <td><img src="imgs/showcase/ad/pcd/sot89-3.png" alt="sot89-3" width="280" /></td>
    <td><img src="imgs/showcase/ad/pcd/tssop-20.png" alt="tssop-20" width="280" /></td>
    <td><img src="imgs/showcase/ad/pcd/qfn-80.png" alt="qfn-80" width="280" /></td>
  </tr>
  <tr>
    <td><img src="imgs/showcase/ad/pcd/soic-8.png" alt="soic-8" width="280" /></td>
    <td><img src="imgs/showcase/ad/pcd/soic-14.png" alt="soic-14" width="280" /></td>
    <td><img src="imgs/showcase/ad/pcd/lqfp-48.png" alt="lqfp-48" width="280" /></td>
  </tr>
</table>

</details>

## 🖥️ Supported EDA Versions

<div align="center">
  <img src="imgs/versions.svg" alt="Supported EDA versions: KiCad 9.0 ~ Latest, Altium Designer 23.x ~ Latest, Cadence SPB 25.1 ~ 26.1" width="900"/>
</div>

## 📖 Project History

<div align="center">
  <img src="imgs/family.svg" alt="npnp/seex family tree: nlbn is retired, npnp and seex are still maintained" width="900"/>
</div>

## 🤝 Contributions and credits

Issues and pull requests are welcome. Run `cargo fmt --all -- --check` and `cargo test --locked` before submitting changes.

Thanks to [easyeda2kicad](https://github.com/uPesy/easyeda2kicad.py) for inspiration, 菊猫 for development support, [emoji 老弟](https://github.com/z217-cpu) for cross-platform testing, [🐏🐏](https://github.com/Cloud-Lightning) for feedback from real projects, [c大佬](https://github.com/linHx54) for Cadence export and 3D model reconstruction, and everyone who tests and reports issues.

## 📄 License

[npnp by kurveno](https://github.com/kurveno/npnp) uses the [npnp Non-Commercial Share-Alike License 1.0](LICENSE). The exporters, model processing, library management code and illustrations adapted from [seex by kurveno](https://github.com/kurveno/seex) retain the seex terms in [LICENSE](LICENSE). This project connects those features to CLI commands and preserves standalone Cadence source export. Third-party Rust crates retain their respective licenses.

## ©️ Copyright Notice

`Altium` and `Altium Designer` are trademarks of Altium Limited. `Cadence`, `OrCAD` and `Allegro` are trademarks of Cadence Design Systems, Inc. `LCSC`, `LCEDA` and `JLC` are trademarks of Shenzhen JLC Technology Group Co., Ltd. `KiCad` is the name and mark of the KiCad project and its developer community, released under the GPL. This project is not affiliated with or endorsed by any of these companies or projects. The names are used only to describe compatibility.
