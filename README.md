# fs-engine-blinc

The 2D engine of the compositor on Blinc. It implements `EngineDraw` of `fs-core-compositor-scene`: it checks the scene, builds one element per client node with the drawer of its block (the block crates of `fs-core-blocks`), draws the trusted layer last and answers the frame. It reads no record, calls no module and decides no action; a gesture goes back as an event aimed at a node id.

First light: the block `empty-state`. The raster (element to frame) is a port; the Blinc raster, the trusted layer drawers and the gesture routing are the next heads.

Written with AI help (Claude Sonnet 5.5, controller C14); AI participation is named openly in this repository.

Working version, only lightly tested, may change.
