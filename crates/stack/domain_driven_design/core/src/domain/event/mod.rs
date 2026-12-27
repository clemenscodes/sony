use crate::layer::DomainLayer;
use crate::layer::Layer;
use core::fmt::Debug;

pub trait DomainEvent: Debug + Layer<Layer = DomainLayer> {}
