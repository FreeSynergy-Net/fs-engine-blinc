# Changelog

Version = tag.

## 0.0.1

- **Added (AI help, Claude Sonnet 5.5): the drawers of the blocks `menu-bar` and `menu-entry`.** The bar is a strip of entries side by side; an entry shows `label` left and `shortcut` right (dimmed), the lines below it are its children, a separator is a rule without label, and a `Disabled` line gets a class and a mark glyph (`x`) so it differs without a style sheet. The drawers read displayed values only and build no route.
- **Added (AI help, Claude Sonnet 5.5): the drawer of the block `status-line`.** Slot `text` is the line, slot `problem` (a flag) makes it a problem line; a mark glyph (`i` or `!`) and a class tell the kinds apart, so a problem stands out without a style sheet. An empty text draws an empty line.
- **Added (AI help, Claude Sonnet 5.5): `BlincEngine`, the first engine on the draw contract of the compositor.** It draws the block `empty-state`, refuses a block without a drawer and a scene that fails the scene check, and takes the raster as a port.
- **Added (AI help, Claude Sonnet 5.5): `BlincRaster`, the Blinc offscreen raster behind the `Raster` port.** The element is painted by Blinc's headless UI and encoded as a PNG; without a graphics adapter it answers `Unavailable` and draws nothing (a pixel row is then reported as not run, never as green). `BlincRaster::prepare` starts the theme state Blinc needs.
- **Added (AI help, Claude Sonnet 5.5): the drawers of `board`, `board-column`, `board-card` and `text`.** The board of the Tasks case: the columns are the children of the board node, the cards the children of a column; a card shows its title, one quiet line of facts, a colour variant and the marks cursor, held, carried and locked. A text run takes the type style of the block `text`; a style the block does not have is refused as `name-bad`.
- **Added (AI help, Claude Sonnet 5.5): the trusted layer is drawn.** The frame with the program name and icon name, the AI mark (when present), the safe zone and the vault or door prompt are placed at the geometry the compositor sent and drawn last, above the client tree, with built-in drawers outside the block registry. A layer is never dropped. A masked slot now shows fixed dots instead of nothing. A pixel row that cannot run (no graphics adapter) prints `NOT RUN` and fails when `FS_REQUIRE_GRAPHICS` is set.
