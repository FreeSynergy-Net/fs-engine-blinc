//! The default look: one style sheet (CSS) with the design tokens as custom properties at its top.
//!
//! Pattern: Strategy – the look is data (CSS); a theme replaces the tokens or the whole sheet. The raster loads it once when its
//! window mounts, so the headless raster and a live window use the same sheet.

/// The name of the one look this engine has.
pub const DEFAULT_NAME: &str = "default";

/// The default look (`assets/default-look.css`): calm, light, every rule on a class the drawers set.
pub const DEFAULT_LOOK: &str = include_str!("../assets/default-look.css");
