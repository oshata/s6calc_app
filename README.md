# S6 Calc

A retro OS 9-inspired multi-modal calculator — **pure-Rust native** (`egui` / `eframe` / `wgpu`) for **Linux, macOS, and iOS**, plus an installable offline **Web PWA**.

- **Web App (PWA):** [https://s6calc.amalgative.com](https://s6calc.amalgative.com)
- **Project Page:** [https://amalgative.com/s6calc](https://amalgative.com/s6calc)
- **macOS (Apple Silicon, native Rust):** Download [`S6_Calc.dmg`](./S6_Calc.dmg) (~6.5 MB, zero WebView)
- **Linux (`x86_64`) & iOS (`arm64` unsigned):** Built automatically by GitHub Actions — see the **Actions → Build Native Rust Apps** workflow artifacts
- **License:** [MIT](./LICENSE)

## Modes

1. **Basic** — arithmetic, percentages, history tape
2. **Scientific** — trig / inverse trig (`2nd`), hyperbolic, roots, powers, logs, factorials, memory (`mc`/`m+`/`m-`/`mr`), `Rad`/`Deg`, `Rand`
3. **Programming** — `OCT` / `DEC` / `HEX`, 32-bit binary grid, `ASCII` / `Unicode` readout, bitwise ops (`AND`, `OR`, `XOR`, `NOR`, `NOT`, `<<`, `>>`, `RoL`, `RoR`, `NEG`, `flip8`, `flip16`)
4. **Graphing** — native vector curve plotter (`y = f(x)` or `x = f(y)`) with custom axis bounds & equation history
5. **Convert** — 14 unit categories (angle, area, currency, data, energy, force, length, power, pressure, speed, temperature, time, volume, weight)
6. **Construction** — imperial & metric compound measurements (`10' 6 3/4"`, `2m 500mm`, `2yrd`), exact 1/32" & mm rounding, waste percentages (`100' + 10%`), `sqFt`/`sqM`, `cuYd`/`cuM`, and `O.C` stud counts (explicit `20' ÷ 16"` or default `16"` spacing)

## Architecture

- **`crates/s6calc-core`** — zero-dependency pure-Rust library containing all 6 engines (safe recursive-descent parsers, zero `eval()`, full unit tests)
- **`crates/s6calc-app`** — pure-Rust `egui`/`eframe` GUI (`wgpu` Metal on macOS & iOS, Vulkan/GL + X11/Wayland on Linux)
- **`ios/`** & **`scripts/build-ios.sh`** — C trampoline (`main.c`) + `Info.plist` linking `libs6calc_app.a` into an unsigned `S6Calc.app` (Simulator or Xcode device signing)
- **`linux/s6-calc.desktop`** — freedesktop `.desktop` entry for Linux packaging
- **`index.html` / `js/` / `styles/` / `sw.js`** — standalone Web PWA deployed to `https://s6calc.amalgative.com`

## Building & Testing

```bash
# Run pure-Rust core tests
cargo test -p s6calc-core

# Run Web PWA construction tests
npm test

# Run native desktop app
cargo run -p s6calc-app --bin s6-calc

# Package native macOS DMG (Apple Silicon)
bash scripts/bundle-macos.sh

# Build native iOS app bundle (unsigned; Xcode required)
bash scripts/build-ios.sh device   # or: sim
```

### Linux System Dependencies

```bash
sudo apt-get install -y libxkbcommon-dev libwayland-dev libgtk-3-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libasound2-dev pkg-config
```

## Notes on iOS Signing

GitHub Actions and `scripts/build-ios.sh device` output an **unsigned** `S6Calc.app` (`arm64`). To install on a physical iPhone or upload to TestFlight/App Store, open/re-sign it with your Apple Developer team (`DEVELOPMENT_TEAM`) and provisioning profile in Xcode.
