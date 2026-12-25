# Checklist

- [x] 26.12. `BlincEngine` implements `EngineDraw`: scene check, drawers found by block name, `block-unsupported` for a block without a drawer, the raster behind a port.
- [x] 26.12. The Blinc raster (element to a PNG frame, offscreen) behind the `Raster` port (`BlincRaster`; without a graphics adapter it answers `Unavailable`).
- [ ] 26.12. The trusted layer (frame with program identity, AI mark, safe zone, door prompt) drawn last with built-in drawers that no client block can address.
- [ ] 26.12. Gestures: input events aimed at a node id (`SceneEvent`), delivered by `deliver`.
- [ ] 26.12. The other blocks (`form-field`, `select`, `table`, `detail-page`, `grid`) as their block crates arrive in `fs-core-blocks`.
- [ ] 26.12. The local path dependencies on `fs-core-compositor-scene` and `fs-core-blocks` become released versions; `fs-core-compositor-scene` still names the frozen `fs-kernel-types` (a card at the compositor).
