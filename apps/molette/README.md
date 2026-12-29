# Molette

A small, dark, French-language settings app for Logitech hardware, built with
React and [shadcn/ui](https://ui.shadcn.com) in a [Tauri](https://tauri.app)
window. It runs on the same base as OpenLogi: the unmodified `openlogi-agent`
keeps owning the mouse and the input hook, and both apps share
`~/.config/openlogi/config.toml`.

Not affiliated with Logitech or AprilNEA. The OpenLogi name and brand assets are
not used here.

![Buttons page](docs/buttons.png)

| Device | Path | Settings |
|---|---|---|
| Logitech mice | agent, over IPC | buttons, gestures, per-app bindings, shortcuts, DPI, wheel, SmartShift, Easy-Switch |
| PRO X 2 LIGHTSPEED | direct HID (`headset.rs`) | battery, sidetone, auto power-off |
| AULA F75 (2.4 GHz receiver) | direct HID (`keyboard.rs`) | battery, backlight effect, colour, brightness, speed, sleep |
| Logitech webcams | UVC (`openlogi-camera`) | lens and image controls, preview |

## Agent version

The IPC protocol is checked for strict equality. This branch is based on
OpenLogi **v0.9.0** (protocol 45) and needs that agent. Molette starts the
installed agent when there is one, otherwise the copy it ships with.

## Develop

Windows, Rust 1.99 (pinned by `rust-toolchain.toml`), Node and pnpm.

```sh
# from the repository root: the agent and overlay Molette ships with
cargo build --release -p openlogi-agent -p openlogi-overlay
mkdir -p apps/molette/src-tauri/binaries
for b in openlogi-agent openlogi-overlay; do
  cp target/release/$b.exe apps/molette/src-tauri/binaries/$b-x86_64-pc-windows-msvc.exe
done

cd apps/molette
pnpm install
pnpm tauri dev     # run
pnpm tauri build   # NSIS installer
pnpm test
(cd src-tauri && cargo test && cargo clippy --all-targets)
# read a connected headset and keyboard, without writing to them
(cd src-tauri && cargo test probe -- --ignored --nocapture)
```

## Known limits

- OpenLogi has no chord without an ordinary key. Holding `Ctrl+Shift` alone taps
  `F20` once as the hold starts, so it does not trigger Windows' own
  `Ctrl+Shift` layout switch.
- The PRO X 2 acknowledges equalizer writes but keeps its previous curve, with or
  without G HUB running, so the equalizer is not offered.
- Logitech keyboards, lighting and long-press bindings are left to OpenLogi.
- The F75 stores all its settings in one 128-byte block, and a wrong block can
  leave it unable to type. Molette only sends back the block it has just read
  twice, with the bytes of the changed setting replaced, then reads it again. The
  block found before the first write is kept in
  `~/.local/share/openlogi/molette-f75-original.json`.
- Key presses are shown only while the Molette window has the focus. Nothing
  listens to the keyboard elsewhere.
- The headset protocol was documented by
  [HeadsetControl](https://github.com/Sapd/HeadsetControl). `headset.rs` is an
  independent implementation.
- The F75 receiver protocol was documented by
  [keylux-linux](https://github.com/headblade-dev/keylux-linux),
  [AULA-F75-configurator](https://github.com/TrueIG/AULA-F75-configurator),
  [dongle-battery](https://github.com/yabogsegodnia/dongle-battery) and
  [aula-f75](https://github.com/JavaProgswing/aula-f75). `keyboard.rs` is an
  independent implementation.

## License

MIT or Apache-2.0, like OpenLogi.
