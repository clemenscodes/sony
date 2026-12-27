mod identifier;
mod name;

pub(super) use identifier::IdentifierAction;
pub(super) use name::NameAction;

use crate::application::command_line::service::Sony;
use stack_domain_driven_design_core::layer::{Layer, PresentationLayer};
use std::fmt::Display;

pub(super) trait Action: Layer<Layer = PresentationLayer> {
    type Report: Display;
    type Error: Display;

    fn try_act(&self, sony: &Sony) -> Result<Self::Report, Self::Error>;
}
