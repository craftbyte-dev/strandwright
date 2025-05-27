//! Calculations for making rope on a ropewalk.
//!
//! A laid rope is built in stages: fibres are spun into yarns, yarns are twisted into
//! strands, and strands are laid up into the rope, each stage twisted the opposite way to
//! the one before so the finished rope holds together. The modules follow those stages and
//! then the questions a ropemaker is asked about the result: what it weighs, what it will
//! hold, how far it stretches and how much yarn and walk it takes to make.

pub mod book;
pub mod braid;
pub mod breaks;
pub mod check;
pub mod cli;
pub mod construction;
pub mod cost;
pub mod count;
pub mod csv;
pub mod date;
pub mod design;
pub mod drawings;
pub mod elastic;
pub mod error;
pub mod fibre;
pub mod form;
pub mod grommet;
pub mod helix;
pub mod hooks;
pub mod json;
pub mod knots;
pub mod log;
pub mod measure;
pub mod numeric;
pub mod packing;
pub mod plan;
pub mod report;
pub mod rope;
pub mod schedule;
pub mod select;
pub mod serving;
pub mod spinning;
pub mod splice;
pub mod strength;
pub mod svg;
pub mod table;
pub mod tar;
pub mod template;
pub mod top;
pub mod topics;
pub mod units;
pub mod walk;
pub mod wet;
pub mod winding;
pub mod yarn;

pub use error::{Error, Result};
