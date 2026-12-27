use crate::value_object::ValueObject;
use core::hash::Hash;

pub trait Identifier: ValueObject + Hash {}
