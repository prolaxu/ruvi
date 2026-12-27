//! The pages in `ui/kit/`, one for each component of the kit, but those in
//! `inputs.rs`. `cargo test -p ruvi-tests --test components buttons` runs a
//! part of it.

#[macro_use]
#[path = "kit/shared.rs"]
mod shared;
use shared::*;

#[path = "kit/all.rs"]
mod all;
#[path = "kit/buttons.rs"]
mod buttons;
#[path = "kit/card.rs"]
mod card;
#[path = "kit/data.rs"]
mod data;
#[path = "kit/display.rs"]
mod display;
#[path = "kit/feedback.rs"]
mod feedback;
#[path = "kit/layout.rs"]
mod layout;
#[path = "kit/lists.rs"]
mod lists;
#[path = "kit/navigation.rs"]
mod navigation;
#[path = "kit/overlays.rs"]
mod overlays;
