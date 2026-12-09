# OmniPatch

**Universal Hardware MIDI Librarian, SysEx Engine & Native Metro Studio UI in Rust**

[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)
[![Profiles](https://img.shields.io/badge/Hardware-898%20MIDI%20Profiles-success.svg)](devices/)
[![Presets](https://img.shields.io/badge/Factory%20Presets-202%2C205%20Indexed-purple.svg)](omnipatch_library.db)
[![Database](https://img.shields.io/badge/SQLite-FTS5%20Search-blue.svg)](https://www.sqlite.org/)
[![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green.svg)](Cargo.toml)

OmniPatch brings vintage analog & digital synthesizers, drum machines, MIDI guitar pedals, outboard rack FX, and digital mixing consoles into a single pure-Rust ecosystem—combining a sub-millisecond SQLite FTS5 patch librarian, hardware-safe SysEx transport, and a standalone native **Metro UI** desktop engine (`metro-ui`).

---

## Screenshots

### Scalable Studio Workspace (Cards & 1U Rack Strips)
*Organize large MIDI rigs by hardware category or physical MIDI port with calm dark Metro cards, signature hardware color rails, live connection status, and a compact 1U Rack Strips view for 20–50+ devices.*

| Grouped Metro Cards (`By Category`) | Compact 1U Rack Strips (`By MIDI Port`) |
| :---: | :---: |
| ![My Studio — Grouped Cards](docs/screenshots/studio_workspace.png) | ![My Studio — 1U Rack Strips](docs/screenshots/studio_rack_strips.png) |

### Hardware Catalog Browser & MIDI Setup Flyout
*Search and filter across 898 MIDI devices by brand or engine, then assign MIDI ports, channels, and SysEx IDs.*

| Hardware Library Browser | Add Hardware MIDI Flyout |
| :---: | :---: |
| ![Hardware Catalog Browser](docs/screenshots/hardware_catalog.png) | ![Add Synth MIDI Flyout](docs/screenshots/add_synth_flyout.png) |

### Model-Specific Parameter Hubs
*Each device adapts its color scheme and capability pivots to match the real physical hardware—hiding unsupported sections (like arpeggiators or multi-part mixers) and keeping all 61 themes tucked inside a searchable Metro dropdown.*

| Roland Juno-106 Colorway | Roland TR-808 Rhythm Colorway |
| :---: | :---: |
| ![Roland Juno-106 Parameter Hub](docs/screenshots/juno_106_hub.png) | ![Roland TR-808 Parameter Hub](docs/screenshots/tr_808_hub.png) |

---

## Highlights

- **Pure Rust Native UI (`metro-ui`):** Cross-platform Windows 8 Modern / Metro UI framework built on `egui`/`eframe` (Linux, macOS, Windows, BSD—zero WebKit/Chromium). Includes **61 declarative hardware palettes**, **41 standalone real-life hardware `.svg` illustrations**, searchable theme & device dropdowns, and scalable Cards / 1U Rack Strips studio views.
- **Capability-Driven Navigation:** Automatically adapts pivot tabs (`Voice Edit`, `Pedal Engine`, `Signal Routing`, `Channel Strips`, `EQ & Dynamics`, `Arpeggiator`, `Effects`, `Global`) to what each unit actually supports.
- **Unified Local Librarian (`rusqlite` + FTS5):** Indexes **202,205 factory presets** across **898 MIDI devices** and **2,882 banks** with sub-millisecond full-text search.
- **Declarative Hardware Profiles (`devices/`):** All 898 instruments, pedals, rack FX, and digital mixers (Yamaha, Tascam, Roland, Mackie, Panasonic/Ramsa) are defined via `profile.yaml` and `factory_presets.json`—no recompilation needed to add or edit gear.
- **Hardware-Safe SysEx Pacing & Checksums:** Configurable inter-byte/inter-message throttling for vintage 8-bit/16-bit UARTs, declarative SysEx templates, and checksum encoders (Roland, Yamaha, Sum 7-bit, E-MU 14-bit, XOR BCC).

---

## Hardware Coverage (861 Models · 198,171 Presets · 105 Brands)

<details>
<summary><strong>Top Manufacturers Breakdown (click to expand)</strong></summary>

| Manufacturer | Models | Factory Presets | Notable Instruments |
| :--- | :---: | :---: | :--- |
| **Roland** | 173 | 46,096 | Juno-106, Jupiter-8, TB-303, TR-808, TR-909, D-50, JD-800, JP-8000, Fantom, SP-404MKII |
| **Korg** | 93 | 20,095 | MS-20, M1, Wavestation, Triton, Prophecy, Z1, Kronos, Nautilus, Minilogue, Volca Series |
| **Yamaha** | 101 | 19,952 | DX7 / DX7-II, CS-80, AN1x, SY77/99, FS1R, EX5, Motif, MONTAGE, MODX |
| **E-MU Systems** | 34 | 14,584 | Orbit-3, XL-1, Proteus 2000, Mo'Phatt, Morpheus, Ultra Proteus, Audity 2000 |
| **Clavia Nord** | 40 | 13,767 | Nord Lead 1/2/2X/3/4/A1, Nord Modular / G2, Nord Stage, Nord Electro, Nord Wave |
| **Alesis** | 24 | 9,562 | Andromeda A6, Fusion, Ion, Micron, QS6/7/8, QSR, SR-16/18 |
| **Sequential / DSI** | 27 | 6,616 | Prophet-5, Prophet-6, Prophet-10, Prophet Rev2, OB-6, Pro-One, Poly Evolver |
| **Waldorf** | 17 | 5,892 | Blofeld, Wave, Quantum, Iridium, Microwave I/II/XT, Micro Q, Kyra |
| **Access Music** | 8 | 4,864 | Virus A, B, C, Indigo, KB, KC, Rack XL, TI / TI2 / Snow |
| **Novation** | 14 | 3,644 | Summit, Peak, Supernova II, Nova, Bass Station / II, Circuit |
| **Ensoniq** | 20 | 3,581 | Fizmo, ASR-10, ESQ-1, SQ-80, VFX, TS-12, Mirage, DP/4 |
| **Moog Music** | 18 | 3,432 | Minimoog Model D, Subsequent 37, Voyager, Matriarch, Mother-32, Moog One |
| **Kurzweil** | 9 | 3,085 | K2000, K2500, K2600, K2700, PC3K, Forte |
| **Oberheim** | 10 | 2,868 | OB-8, OB-Xa, OB-X8, Matrix-6, Matrix-12, Matrix-1000, Xpander |
| **+ 91 More Brands** | 273 | 42,000+ | Akai, Arturia, ASM, Boss, Casio, Elektron, Eventide, Kawai, Lexicon, Modal, PPG, UDO, etc. |

</details>

---

## Quick Start

### 1. Launch the Native Metro Desktop UI
```bash
cargo run -p metro-ui --example metro_native_desktop
```

### 2. Build & Use the CLI
```bash
cargo build --release

# List all 861 loaded synthesizer profiles
./target/release/omnipatch devices list --dir devices/

# Inspect a synth's architecture and parameters
./target/release/omnipatch devices show "Juno-106" --dir devices/

# Format a declarative SysEx parameter edit message
./target/release/omnipatch sysex param-edit cz101 20 80

# Sub-millisecond FTS5 preset search
./target/release/omnipatch librarian search "TB-303" --db omnipatch_library.db

# List MIDI input/output ports (enable `--features omnipatch-midi/native-midi` for hardware ports)
./target/release/omnipatch midi ports
```

### 3. Rebuild the SQLite Librarian Database
After adding or editing profiles in `devices/`:
```bash
python3 tools/seed_librarian_db.py
```

---

## Workspace Architecture

```text
omnipatch/
├── crates/
│   ├── metro-ui/             # Standalone native Rust Windows 8 Metro UI framework (egui/eframe)
│   │   ├── src/              # Themes, real-life hardware graphics, studio workspace, widgets, store
│   │   └── examples/         # Runnable native desktop app (`metro_native_desktop`)
│   ├── omnipatch-core/       # SysEx validation, declarative templates, checksums, pacing/throttling
│   ├── omnipatch-profile/    # Declarative YAML profile & factory_presets.json loader/registry
│   ├── omnipatch-librarian/  # SQLite + FTS5 full-text patch database engine
│   ├── omnipatch-midi/       # Cross-platform MIDI I/O (`midir`) and virtual loopback transport
│   ├── omnipatch-desktop/    # Desktop service layer bridging profiles, SysEx, librarian, and MIDI
│   └── omnipatch-cli/        # Command-line interface (`omnipatch`)
├── devices/                  # 861 declarative hardware profiles & factory preset banks
├── docs/screenshots/         # UI screenshots
├── resources/                # Reference manuals & SysEx dump archive workflow
└── tools/                    # Librarian DB seeder (`seed_librarian_db.py`) & PDF manual scanner
```

---

## License

Dual-licensed under **MIT** or **Apache-2.0**.
