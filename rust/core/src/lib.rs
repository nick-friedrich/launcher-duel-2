//! Everything both launchers share: apps, icons, search, calculator, clipboard and emoji.
//! No UI framework types in here.

mod apps;
mod calc;
mod clipboard;
mod model;
mod search;

pub use apps::{Entry, installed, open};
pub use calc::calculate;
pub use clipboard::{Clip, Clipboard, copy};
pub use model::*;
pub use search::{score, search};
