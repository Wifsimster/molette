# Molette

A small, dark, French-language settings app for Logitech mice, headsets,
microphones and webcams, the AULA F75 keyboard, the Norwii N76
presentation remote, and Shokz headsets and DJI microphones on Bluetooth. The interface is React and
[shadcn/ui](https://ui.shadcn.com) in a [Tauri](https://tauri.app) window. A
background service, `molette-agent`, owns the mouse and the input hook; its
engine lives in [`crates/`](../../crates).

![Buttons page](docs/buttons.png)

| Device | Path | Settings |
|---|---|---|
| Logitech mice | agent, over IPC | buttons, gestures, per-app bindings, shortcuts, DPI, wheel, SmartShift, Easy-Switch |
| PRO X 2 LIGHTSPEED | direct HID (`headset.rs`) | battery, sidetone, auto power-off |
| The same headset, Yeti microphones | Windows Core Audio (`audio.rs`) | volume, mute, default device, live level |
| Shokz headsets, DJI Mic (Bluetooth) | Windows device tree (`bluetooth.rs`) and Core Audio | battery, volume, mute, default device, live level |
| AULA F75 (2.4 GHz receiver) | direct HID (`keyboard.rs`) | battery, Windows/Android/Mac mode, Windows key lock, knob, response time, backlight, sleep |
| Norwii N76 (USB receiver) | the agent's keyboard hook | the action of each button, and the applications they apply in |
| Logitech webcams | UVC (`molette-camera`) | lens and image controls, preview |

## Files

| Path | Content |
|---|---|
| `~/.config/molette/config.toml` | every setting |
| `~/.local/share/molette/assets/<name>.png` | the picture of a device outside Logitech's catalogue, such as `dji_mic_mini_2.png` |
| WebView2 local storage | the order of the devices in the sidebar |
| `~/.local/share/molette/assets` | device images; nothing is downloaded, the Yeti's is copied from G HUB |

## Develop

Windows, Rust (version pinned by `rust-toolchain.toml`), Node 24+ and pnpm.

```sh
# from the repository root: the background programs
cargo build --release -p molette-agent -p molette-overlay
mkdir -p apps/molette/src-tauri/binaries
for b in molette-agent molette-overlay; do
  cp target/release/$b.exe apps/molette/src-tauri/binaries/$b-x86_64-pc-windows-msvc.exe
done

cd apps/molette
pnpm install
pnpm tauri dev
pnpm test
(cd src-tauri && cargo test && cargo clippy --all-targets)
# read a connected headset and keyboard, without writing to them
(cd src-tauri && cargo test probe -- --ignored --nocapture)
```

## MCP server

`molette --mcp` serves the [Model Context Protocol](https://modelcontextprotocol.io)
over its standard input and output (`mcp.rs`). An assistant's program starts it with:

```json
{
  "mcpServers": {
    "molette": {
      "command": "C:\\Users\\you\\AppData\\Local\\Programs\\Molette\\molette.exe",
      "args": ["--mcp"]
    }
  }
}
```

It lists and reads the devices, and changes the pointer, wheel, buttons, keyboard,
headset, sound and webcam. Buttons only take actions of the catalogue: no program,
no text, no shortcut of one's own. Devices go by name, so serial numbers are never
sent. An update ends the running servers, because they use the file it replaces.

## Releases

Every push to `main` runs [semantic-release](https://semantic-release.gitbook.io)
without repeating the checks its pull request passed. `feat:` and `fix:` commits produce a new version: the
workflow builds an MSI for x64 (`scripts/release.mjs`), signs it for the updater,
and publishes it with `latest.json`. The version only exists in the release; the
repository keeps `0.0.0`.

The agent runs `molette --background` every fifteen minutes (`app_timer.rs`). That
process has no window. It shows a window above the others for the batteries that
have run low or finished charging (`alerts.rs`), installs a new version if there is one (`update.rs`), and
leaves. If the app is open, it takes the request over, and installs once its
window closes. The settings page can also ask for a check (`check_update`).

Updates are signed with a key held in the repository secrets
`TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Installed
copies refuse anything else, so losing that key means a manual reinstallation.
`installer.wxs` is Tauri's template, changed to install per user, which needs no
administrator prompt.

## Known limits

- The agent has no chord without an ordinary key. Holding `Ctrl+Shift` alone taps
  `F20` once as the hold starts, so it does not trigger Windows' own
  `Ctrl+Shift` layout switch.
- The PRO X 2 acknowledges equalizer writes but keeps its previous curve, with or
  without G HUB running, so the equalizer is not offered.
- Logitech keyboards, lighting and long-press bindings have no interface yet.
- The F75 stores all its settings in one 128-byte block, and a wrong block can
  leave it unable to type. Molette only sends back the block it has just read
  twice, with the bytes of the changed setting replaced, then reads it again. The
  block found before the first write is kept in
  `~/.local/share/molette/molette-f75-original.json`.
- The N76's receiver is a plain USB keyboard. A low-level hook must decide on a
  key before Windows says which keyboard sent it, and a withheld key is never
  attributed at all. So ▭, ∧ and ∨ (Tab, up, down) are only rebound in chosen
  applications with the receiver plugged in, and there on every keyboard. The
  volume buttons also send a HID report just before their key, which the agent
  reads (`crates/molette-hook/src/windows/presenter.rs`) to leave other
  keyboards' volume keys alone. Long presses are other keys, sent by the remote.
- Key presses are shown only while the Molette window has the focus. Nothing
  listens to the keyboard elsewhere. While a shortcut is recorded, a keyboard hook
  (`recorder.rs`) keeps the chord from programs that use it themselves; a chord
  Windows reserves, such as `Win+L`, still cannot be recorded.
- The headset protocol was documented by
  [HeadsetControl](https://github.com/Sapd/HeadsetControl). `headset.rs` is an
  independent implementation.
- The F75 receiver protocol was documented by
  [keylux-linux](https://github.com/headblade-dev/keylux-linux),
  [AULA-F75-configurator](https://github.com/TrueIG/AULA-F75-configurator),
  [dongle-battery](https://github.com/yabogsegodnia/dongle-battery),
  [aula-f75](https://github.com/JavaProgswing/aula-f75) and
  [aula-f75-hub](https://github.com/bakiakyol/aula-f75-hub). `keyboard.rs` is an
  independent implementation.

## License

MIT, see `LICENSE`. `crates/molette-hidpp` is 0BSD.
