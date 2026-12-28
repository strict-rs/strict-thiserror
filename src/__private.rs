//! Derive expansions in downstream crates access these exports by name.
//! A patch of the derive must also work with the oldest runtime that admits it.

#[doc(hidden)]
pub use core::error::Error;
#[cfg(feature = "std")]
#[doc(hidden)]
pub use std::backtrace::Backtrace;

#[doc(hidden)]
pub use crate::aserror::AsDynError;
#[doc(hidden)]
pub use crate::display::AsDisplay;
#[cfg(error_generic_member_access)]
#[doc(hidden)]
pub use crate::provide::ThiserrorProvide;
#[doc(hidden)]
pub use crate::var::Var;
