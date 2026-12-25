# fs-engine-blinc

The 2D engine of the compositor on Blinc. It implements `EngineDraw` of `fs-core-engine-contract`: it checks the scene, builds one element per client node with the drawer of its block (the engine-free blocks are described in `fs-core-component`) and answers the frame. It reads no record, calls no module and decides no action; a gesture goes back as an event aimed at a node id.

Blocks drawn today: `empty-state`, `board`, `board-column`, `board-card` and `text`, the blocks the cases of the first goal use. The Blinc raster draws the pixels offscreen into a PNG; without a graphics adapter it answers `Unavailable` and a pixel row is reported as not run. The trusted layer (frame, AI mark, safe zone) and the gesture routing are not drawn yet: they are cards in the CHECKLIST.

Written with AI help (Claude Sonnet 5.5); AI participation is named openly in this repository.

Working version, only lightly tested, may change.
