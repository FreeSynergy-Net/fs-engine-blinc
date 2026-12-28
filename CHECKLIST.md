# Checklist

- [ ] 28.12. (A1 K3) The literal "AI" of the AI mark in `trusted.rs` is a readable string of the engine: make it an engine text (text object, language of the window) when the engine has a words source.
- [ ] 28.12. (A1 M1, first landing) The landing head of this repository has NO `.fs/ci-patch.toml` and a Cargo.lock made from the index (as for fs-core-engine): script `/srv/FreeSynergy/.scratch/c14/land-prep-engine-blinc.sh` once the index carries fs-core-code 0.4.x, fs-core-engine-contract/kit and fs-core-component; main is created on a tick.
- [ ] 28.12. (A4) The prompt and the safe zone have opaque rules in the default look (done); open: a pixel row that the prompt interior is the surface colour with a hostile client drawing below, and the vault and door borders in a real picture.
- [ ] 28.12. Block `gantt` drawer (built, CI-only): open: the time axis with ticks (parts `axis`, `tick`, zone and scale as the drawer's), arrowheads on the link lines and a gap for a lag, the text of an empty chart (today the node's `notice` slot; the reason comes from the page), the diamond glyph of a milestone in a real picture (font coverage), the bar labels clipped to the bar, a pixel row for the critical border; `fs-plannings` hands records, never geometry.
- [x] 26.12. `BlincEngine` implements `EngineDraw`: scene check, drawers found by block name, `block-unsupported` for a block without a drawer, the raster behind a port.
- [x] 26.12. The Blinc raster (element to a PNG frame, offscreen) behind the `Raster` port (`BlincRaster`; without a graphics adapter it answers `Unavailable`).
- [x] 26.12. The trusted layer (frame with the program name, AI mark, safe zone, vault or door prompt) is drawn last with built-in drawers that no block name can reach; a layer is never dropped. Open: the real look of the frame and the prompt (today a plain bar and a titled box).
- [ ] 26.12. Gestures: input events aimed at a node id (`SceneEvent`), delivered by `deliver`.
- [ ] 26.12. The other blocks (`form-field`, `select`, `table`, `detail-page`, `grid`) as their values arrive in `fs-core-component`.
- [ ] 26.12. The dependencies on `fs-core-engine-contract`, `fs-core-engine-kit` and `fs-core-component` are version dependencies on the index; until those are released the lock and the CI cannot resolve them.
- [ ] 26.12. Card: follow upstream Blinc (the mirror tag is 11 commits behind upstream main): a new mirror tag on an upstream commit, then re-run the rows.
- [ ] 26.12. Card: a runner with a graphics adapter sets `FS_REQUIRE_GRAPHICS=1`, so the pixel rows can never be silently skipped there.
- [ ] 26.12. The Blinc drawer of the block `timeline` (Gantt), after the block exists in `fs-core-component` (see its card); the drawer reads only the node's displayed rows.
- [ ] 27.12. Card: the contract dependency of `fs-engine-blinc` moves to the contract version that carries `STATUS_LINE`, `MENU_BAR`, `MENU_ENTRY` (the drawers use the constants, K1); until then the local patch of branch c14/window-block-names stands in.
- [ ] 27.12. Card: minimal `form-field` drawer (a labelled box showing its text slot, a Focused cue that is not colour only) for the first real form.
- [ ] 28.12. Card: the pixel rows need a real graphics adapter; the hosted Windows runner has only a software adapter whose readback fails (`BlincRaster::available()` is false there, rows say NOT RUN): run the pixel rows on a runner with a GPU or a working software adapter, and name the NOT RUN rows in the run summary.
