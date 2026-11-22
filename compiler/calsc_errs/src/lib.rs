//!
//! Crate that introduces the diagnostic (most commonly named the error system) of the Calscin compiler!
//!

#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, feature(doc_notable_trait))]

use std::ops::{Add, Sub};

pub mod diags;
pub mod span;

pub mod level;

pub use diags::{Diagnostic, DiagnosticCode};
pub use level::Level;

macro_rules! impl_positions {
    (
        $(
            $(#[$attr:meta])*
            $vis:vis struct $ident:ident($inner_vis: vis $inner_ty:ty);
        )*
    ) => {
        $(
            $(#[$attr])*
            $vis struct $ident($inner_vis $inner_ty);

            impl Add for $ident {
                type Output = $ident;

                #[inline(always)]
                fn add(self, rhs: $ident) -> $ident {
                    $ident(self.0 + rhs.0)
                }
            }

            impl Sub for $ident {
                type Output = $ident;

                #[inline(always)]
                fn sub(self, rhs: $ident) -> $ident {
                    $ident(self.0 - rhs.0)
                }
            }
        )*
    };
}

impl_positions! {
    #[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
    pub struct BytePos(pub u32);
}
