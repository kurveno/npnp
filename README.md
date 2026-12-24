<h1 align="center">npnp (Normalize Pin Net Pad)</h1>

<div align="center">

[![release](https://img.shields.io/github/v/release/kurveno/npnp?display_name=tag)](https://github.com/kurveno/npnp/releases) [![crates.io](https://img.shields.io/crates/v/npnp)](https://crates.io/crates/npnp) [![license](https://img.shields.io/badge/license-Non--Commercial-blue)](LICENSE) [![CI](https://img.shields.io/github/actions/workflow/status/kurveno/npnp/ci.yml)](https://github.com/kurveno/npnp/actions/workflows/ci.yml) [![downloads](https://img.shields.io/github/downloads/kurveno/npnp/total)](https://github.com/kurveno/npnp/releases)

![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust&logoColor=white) ![CLI](https://img.shields.io/badge/UI-command%20line-4b5563) ![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-0078D6?logo=windows&logoColor=white) ![tokio](https://img.shields.io/badge/Async-tokio-14b8a6) ![reqwest](https://img.shields.io/badge/HTTP-reqwest-2ea44f)

</div>

<p align="center"><a href="README.en.md">English</a> | <a href="README.md">简体中文</a></p>

**npnp** 是 [seex](https://github.com/kurveno/seex) 的命令行版本。用立创商城编号就可以从立创 EDA / EasyEDA 获取元件，批量生成 Altium Designer、KiCad 或 Cadence 库。也可以在终端中检查已有的库、合并文件和导出 BOM。构建和运行均无需安装 seex。

> [!WARNING]
> 使用前请对照数据手册核对符号引脚、焊盘编号和尺寸、封装方向及 3D 模型位置。发现问题请[提交 Issue](https://github.com/kurveno/npnp/issues/new)，并附上元件编号、命令、EDA 版本和截图。

## ✨ 功能与工作流

<div align="center">
  <img src="imgs/workflow-zh.svg" alt="npnp/seex 工作流：立创商城编号 → seex / npnp → KiCad、Altium、Cadence" width="900"/>
</div>

## 🚀 快速开始

从 [Releases](https://github.com/kurveno/npnp/releases) 下载对应平台的程序并加入 `PATH`。预编译包支持 Windows x64 / ARM、Linux x64 / ARM 和 Apple 芯片 Mac（aarch64）。也可以用 `cargo install npnp` 安装已发布的版本。在当前源码目录运行 `cargo build --release --locked` 可以构建本分支的功能。生成的可执行文件为 `target/release/npnp`，Windows 下为 `npnp.exe`。

先搜索元件，再导出到 KiCad。`npnp p` 会打印常用示例，`npnp kicad --help` 等命令可查看完整选项。

```sh
npnp search C2040 --limit 5
npnp kicad C2040 -o example --name MyParts
npnp p
```

批量导出时，将以下内容保存为 `ids.txt`。追加示例中的 `new_ids.txt` 用同样的格式填写其他编号。

```text
C2040
C25804
```

- `-i` 从文本中提取并去重元件编号。批量导出及模型下载可用 `-j 8` 控制并发数，默认值为 4。
- `--language en` 请求英文元数据。`auto`（默认）和 `zh` 使用源数据。
- 默认导出全部目标。KiCad 和 Cadence 可用 `--symbol`、`--footprint`、`--3d` 选择所需内容。`--full` 选择全部。
- 导出器保留 STEP 模型的局部坐标，通过封装中的旋转和偏移量放置模型。默认尝试清理 EasyEDA 标志。`model` 和三种 EDA 导出命令都支持 `--keep-model-logo`。

## Altium Designer

```sh
npnp altium C2040 -o one_part --schlib --stroke-color 0B3868 --fill-color none
npnp altium -i ids.txt -o altium_libs --name MyParts -j 8
npnp altium -i new_ids.txt -o altium_libs --name MyParts --append
npnp altium -i ids.txt -o altium_parts --separate
```

默认生成 `.SchLib` 和 `.PcbLib`，可用 `--schlib` 或 `--pcblib` 单独选择。单元件也支持用关键词和 `--index` 选择搜索结果。原理图线条色和填充色默认为 `0B3868` 和 `FFFFE0`，可指定六位十六进制 RGB 值，或用 `--fill-color none` 设置透明填充。

批量导出默认合并为一套库，库名取输入文件的主文件名。`--name` 可指定库名，`--separate` 按元件分别导出。追加请使用 `-i` 和 `--append`，并包含原理图库。如果目录中只有一套库，可省略 `--name`。

## KiCad

```sh
npnp kicad -i ids.txt -o kicad_libs --name MyParts
npnp kicad -i new_ids.txt -o kicad_libs --name MyParts --append
npnp kicad -i ids.txt -o project --name BoardParts --project-relative
```

完整导出包含 `MyParts.kicad_sym`、`MyParts.pretty/` 和 `MyParts.3dshapes/`。KiCad 与 Cadence 默认用输出目录名作为库名。单元件可以直接添加到 KiCad 库。已有库的批量导出需要 `--append`。即使指定 `--force`，仍会根据库名和导出目标跳过检查点已记录的元件。

手动配置时，在 KiCad 中添加符号库和封装库，将路径变量 `MyParts` 指向 `kicad_libs` 的绝对路径。默认模型引用为 `${MyParts}/MyParts.3dshapes/…`。如果把模型目录放在项目根目录下，使用 `--project-relative` 生成 `${KIPRJMOD}` 引用。

也可以先启动一次 KiCad，再关闭它，运行以下命令注册已有库，或在导出时加 `--register`。只有显式注册才会修改最新版本的本机 KiCad 库表和路径变量。

```sh
npnp library register -i kicad_libs --name MyParts
```

## Cadence · OrCAD Capture / Allegro

```sh
npnp cadence -i ids.txt -o cadence_libs --name MyParts
npnp cadence -i new_ids.txt -o cadence_libs --name MyParts --append
```

默认导出源文件，无需安装 Cadence。将 `MyParts.xml` 导入 Capture。在 Allegro 中检查并加载 `MyParts_allegro/MyParts.il`，该脚本会调用各封装脚本并生成文件。STEP 模型位于 `MyParts_step/`。`--append` 保留已有的同名元件，`--force` 允许替换同名输出。

在已安装 Cadence SPB 的 Windows 机器上加 `--native`，可直接调用本机工具生成原生库。默认从 `CDSROOT` 或安装目录自动查找 SPB，也可手动指定。

```sh
npnp cadence -i ids.txt -o cadence_libs --name MyParts --native --cadence-root D:/Cadence/SPB_25.1
```

默认在 `MyParts_cadence/` 下生成 `MyParts.olb`、`footprints/`（`.dra`、`.psm`、`.pad`）和 `3d/`。默认合并到已有 Capture 库。`--new-library` 在旁边新建库。用 `--olb`、`--footprint-dir`、`--padstack-dir` 和 `--model-dir` 调整路径，相对路径从 `-o` 目录起算。更多分类占位符和产品选项见 `npnp cadence --help`。

## 🔎 搜索、下载与 BOM

```sh
npnp search TYPE-C --limit 5
npnp source C2040 -o sources
npnp download-obj TYPE-C --index 1 -o obj
npnp model C2040 -o step_models
npnp model -i ids.txt -o models -j 8
npnp bom -i ids.txt -o bom.csv --language en
```

`source` 保存符号和封装的上游 JSON，`download-obj` 下载 OBJ 和 MTL，`model` 下载 STEP。`bom` 为每个唯一编号生成一行，数量固定为 1。无法获取元数据时保留编号，并将状态标为 `unavailable`。BOM 和库检查报告均支持 `.csv` 和 `.md`，覆盖已有报告需要 `--force`。

## 🗂️ 本地库管理

```sh
npnp library list -i kicad_libs
npnp library inspect kicad_libs/MyParts.kicad_sym -o report.md
npnp library inspect altium_libs/MyParts.PcbLib
npnp merge -i altium_parts -o merged/MyParts
npnp merge -i kicad_libs -o merged/BoardParts
```

`list` 向下扫描最多三级目录，不修改文件。`inspect` 可读取 `.SchLib`、`.PcbLib`、`.kicad_sym` 和 `.kicad_mod`。`merge` 离线合并一个目录中的同类库，`-o` 为不带扩展名的输出路径。请将 KiCad 和 Altium 输入分开，Altium 和 KiCad 合并默认不会覆盖已有输出，使用 `--force` 可以替换已有输出。

按编号或名称删除 Altium / KiCad 元件时，先预览并备份库。`--apply` 会就地修改同一套库，连带删除派生符号及不再使用的关联封装和模型。空的 Altium 库文件可能被删除。

```sh
npnp library remove kicad_libs/MyParts.kicad_sym C2040
npnp library remove kicad_libs/MyParts.kicad_sym C2040 --apply
```

## 🧩 导出示例

<details>
  <summary>KiCad 符号与封装示例</summary>

<table>
  <tr>
    <td><img src="imgs/showcase/kicad/sch_pcb/sch_pcb_1.png" alt="KiCad 符号与封装示例 1" width="280" /></td>
    <td><img src="imgs/showcase/kicad/sch_pcb/sch_pcb_2.png" alt="KiCad 符号与封装示例 2" width="280" /></td>
    <td><img src="imgs/showcase/kicad/sch_pcb/sch_pcb_3.png" alt="KiCad 符号与封装示例 3" width="280" /></td>
  </tr>
  <tr>
    <td><img src="imgs/showcase/kicad/sch_pcb/sch_pcb_4.png" alt="KiCad 符号与封装示例 4" width="280" /></td>
    <td><img src="imgs/showcase/kicad/sch_pcb/sch_pcb_5.png" alt="KiCad 符号与封装示例 5" width="280" /></td>
    <td><img src="imgs/showcase/kicad/sch_pcb/sch_pcb_6.png" alt="KiCad 符号与封装示例 6" width="280" /></td>
  </tr>
</table>

</details>

<details>
  <summary>KiCad 3D 模型示例</summary>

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
  <summary>Altium SCH + 3D 模型库示例</summary>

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
  <summary>Altium PCB 示例</summary>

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

## 🖥️ 支持的 EDA 版本

<div align="center">
  <img src="imgs/versions-zh.svg" alt="支持的 EDA 版本：KiCad 9.0 ~ Latest、Altium Designer 23.x ~ Latest、Cadence SPB 25.1 ~ 26.1" width="900"/>
</div>

## 📖 项目历程

<div align="center">
  <img src="imgs/family-zh.svg" alt="npnp/seex 家族树：nlbn 已停止维护，npnp 与 seex 仍在维护" width="900"/>
</div>

## 🤝 贡献和致谢

欢迎提交问题和改进。提交前可运行 `cargo fmt --all -- --check` 和 `cargo test --locked`。

感谢 [easyeda2kicad](https://github.com/uPesy/easyeda2kicad.py) 带来的启发、菊猫的开发支持、[emoji 老弟](https://github.com/z217-cpu) 的跨平台测试、[🐏🐏](https://github.com/Cloud-Lightning) 的项目反馈、[c大佬](https://github.com/linHx54) 的 Cadence 导出和 3D 重建工作，以及所有参与测试和反馈的用户。

## 📄 许可证

[npnp by kurveno](https://github.com/kurveno/npnp) 使用 [npnp 非商业相同方式共享许可证 1.0](LICENSE)。从 [seex by kurveno](https://github.com/kurveno/seex) 移植的导出、模型处理和库管理代码及插图保留 [LICENSE](LICENSE) 中的 seex 条款。本项目将这些功能接入命令行，并保留独立的 Cadence 源文件导出。第三方 Rust 依赖遵循各自的许可证。

## ©️ 版权声明

`Altium`、`Altium Designer` 是 Altium Limited 的商标；`Cadence`、`OrCAD`、`Allegro` 是 Cadence Design Systems, Inc. 的商标；`立创商城`、`立创EDA`、`嘉立创` 是深圳嘉立创科技集团股份有限公司的商标。`KiCad` 是 KiCad 项目及其开发者社区的名称与标识，代码以 GPL 发布。本项目与上述公司及项目均无隶属或关联关系，相关名称仅用于说明兼容性。
