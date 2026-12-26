# Calculator

Desktop calculator for Linux built with Rust and [Pleiades Lightweight](https://github.com/T3-project/pleiadesUIKit/tree/64a03115e0e007a168228b7e24aa44dab79fb503/crates/pleiades-lightweight).
The layout takes inspiration from GNOME Calculator. The UI and engine are implemented independently.

![Basic mode](docs/basic.png)

![Advanced mode](docs/advanced.png)

Run `cargo run --release --locked`. On Arch use Rust, base-devel, Fontconfig, libxkbcommon, libxkbcommon-x11 and X11 or Wayland.
Open the title menu to switch modes. Enter or = evaluates, Escape clears, Ctrl+Z and Ctrl+Y undo and redo.
Click a history row to recall its answer. The last 200 entries stay in memory until you close the app.

- Basic supports parentheses, powers, factorial, mod and postfix % (divide by 100).
- Advanced supports degrees or radians, complex numbers, inverse and hyperbolic functions. Try `sqrt(-1)` or `log(8,2)`.
- Financial uses end-of-period payments, positive magnitudes and fractional rates per period. Try `pmt(1200,1%,12)`. Currency conversion uses a rate you enter with `fx(amount,rate)`.
- Programming uses unsigned 8/16/32/64-bit arithmetic, wrapping at the selected width. Choose the base before typing. % means remainder here.
- Keyboard hides the keypad. Type expressions such as `(30*5)/15`.
- Conversion updates while typing a number. Choose a category and the source and destination units.

Non-integer calculations use double precision and formatted results. Expressions are limited to 512 bytes.
This app does not fetch currency quotes. See Menu → About for Slint attribution.

## Checks and distribution

Run `cargo fmt --check`, `cargo test --release --locked`, `cargo build --release --locked` and
`xvfb-run -a bash .github/scripts/smoke.sh` with xdotool. Main publishes an unsigned rolling Arch
package after Quality. Signing belongs to [T3 Packages](https://github.com/T3-project/packages).
The Lightweight updater checks the released tag, publisher and build, then opens a Cargo pin PR and waits for Quality on the exact revision before merging.
