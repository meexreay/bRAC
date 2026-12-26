#![allow(non_snake_case)]

use std::error::Error;

pub mod chat;
pub mod proto;

pub type BoxedError = Box<dyn Error + Sync + Send>;