# Spectrum for Popamp

![Spectrum running full screen: green to pink bars, each with a fading trail above it](screenshot.png)

A [Popamp](https://github.com/popamp/popamp) visualizer plug-in: bars of
the sound's spectrum, each leaving a trail that rises and fades. The
colours drift slowly, so the picture keeps changing on a monitor left
running.

Its one setting, Bars, draws each bar as a solid line (Lines, the default)
or cut into boxes as tall as the bar is wide, with rounded corners and a
small gap between them (Boxes). It is on the plug-in's page in
Preferences.

It is also the example of a visual plug-in, settings included.
`src/lib.rs` is the two calls, `api_version` and `scene` (which reads the
setting from the plug-in's configuration), described in
[popamp-plugin-api](https://github.com/popamp/popamp-plugin-api);
the `.wgsl` files are the shaders. The plug-in says what to draw and the
player makes every GPU call, so it needs no permissions.

## Install

You need Popamp Plus 1.4.0 or newer. From
[apt.popamp.app](https://apt.popamp.app):

```sh
sudo apt install popamp-plugin-spectrum
```

Or, with any build with visualizers
(`cargo build --release --features visualizers`), clone it into Popamp's
plug-ins folder:

```sh
git clone https://github.com/popamp/plugin-spectrum ~/.local/share/popamp/plugins/spectrum
```

The folder must be called `spectrum`, the plug-in's id. Then in Popamp:
Options > Plug-ins…, tick Spectrum and press OK. It opens from the
Visualization menu. F toggles full screen, Esc leaves it or closes the
window.

To update: `git pull` in that folder.

## Build

```sh
rustup target add wasm32-unknown-unknown   # once
./build.sh                                 # writes plugin.wasm
cargo test                                 # draws the real scene natively
```

The tests use the player's own renderer, so they check that the shaders
compile and what they draw. A machine with no GPU skips the drawing.

`plugin.wasm` is committed, so cloning the repository installs a working
plug-in; rebuild it with `./build.sh` whenever `src/` changes.

## License

MIT or Apache-2.0, at your option.
