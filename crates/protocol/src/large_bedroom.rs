#[cfg(feature = "alloc")]
use crate::{affector, reading};

pub mod airbox;
pub mod bed;
pub mod desk;
pub mod desk_right;

#[cfg(feature = "alloc")]
reading::tree::all_nodes! {Reading; ReadingDiscriminants; Bed, Desk, Radiator, Airbox, DeskRight}

#[cfg(feature = "alloc")]
affector::tree::all_nodes! {Affector; AffectorDiscriminants; Bed, Airbox}
