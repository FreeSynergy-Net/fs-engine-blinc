# Changelog

Version = tag.

## Unreleased

- **Added (AI help, Claude Sonnet 5.5): `BlincEngine`, the first engine on the draw contract of the compositor.** It draws the block `empty-state`, refuses a block without a drawer and a scene that fails the scene check, and takes the raster as a port.
- **Added (AI help, Claude Sonnet 5.5): `BlincRaster`, the Blinc offscreen raster behind the `Raster` port.** The element is painted by Blinc's headless UI and encoded as a PNG; without a graphics adapter it answers `Unavailable` and draws nothing (a pixel row is then reported as not run, never as green). `BlincRaster::prepare` starts the theme state Blinc needs.
