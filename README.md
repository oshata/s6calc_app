# S6 Calc

A retro OS 9-inspired multi-modal calculator built with vanilla HTML, CSS, ES modules, and Tauri v2 for macOS.

- **Web App (PWA):** [https://s6calc.amalgative.com](https://s6calc.amalgative.com) — installable & works offline
- **macOS App (Apple Silicon):** Download [`S6_Calc.dmg`](./S6_Calc.dmg) (v1.1.0, Tauri v2)
- **License:** [MIT](./LICENSE)

## Modes

1. **Basic** — everyday arithmetic, percentages, history tape
2. **Scientific** — trig, hyperbolic, roots, powers, logs, constants
3. **Programming** — OCT / DEC / HEX, binary bit view, ASCII / Unicode readout, bitwise ops, byte flips
4. **Graphing** — interactive canvas plotter with custom axis bounds & equation history
5. **Convert** — 14 unit categories (angle, area, currency, data, energy, force, length, power, pressure, speed, temperature, time, volume, weight)
6. **Construction** — imperial & metric compound measurements (`10' 6 3/4"`, `2m 500mm`, `2yrd`), exact 1/32" & mm rounding, waste percentages (`100' + 10%`), `sqFt` / `sqM`, `cuYd` / `cuM`, and `O.C` stud counts (explicit `20' ÷ 16"` or default `16"` spacing)

## Development

```bash
# Run unit tests (Construction engine)
npm test

# Install Tauri CLI
npm install

# Run desktop app in dev mode
npm run dev

# Build macOS DMG bundle
npx tauri build --bundles dmg
```

To preview the web PWA locally, serve the repo root with any static HTTP server (e.g. `npx serve .` or `python3 -m http.server 8000`).

## What's Fixed in v1.1.0

- Restored **Construction** mode across both Web and Tauri desktop builds.
- Fixed fraction parsing (`1/2"`, `3/4"`, `6 5/16"`, `10' 3/8"`, `10' 6 3/4"`) and removed HTML quote-escaping bugs.
- Replaced `eval()` in the construction engine with a safe recursive-descent parser supporting `×`, `÷`, `/`, parentheses, unary `+/-`, `π`, and waste percentages.
- Fixed negative measurement formatting, 1/32" carry/rounding, exact `25.4 mm/in` metric formatting, smart fraction entry, and `sfM` → `sqM` label typo.
- Added `O.C` default `16"` spacing when no explicit division operator is entered.
- Converted the site into an installable offline PWA (manifest, icons, service worker) while excluding `S6_Calc.dmg` from cache.
