//! Represent a term or sentence in singular vs. plural forms, in an
//! efficient way.

use std::{borrow::Cow, fmt::Debug};

pub trait PluralityDisplay: Debug + Sync + Send {
    fn for_plurality(&self, n: usize) -> Cow<'static, str>;
}

impl PluralityDisplay for String {
    fn for_plurality(&self, _n: usize) -> Cow<'static, str> {
        self.clone().into()
    }
}

#[macro_export]
macro_rules! def_plural {
    { $T:tt = $SINGULAR:expr, $PLURAL:expr } => {
        #[derive(Debug, Clone)]
        pub struct $T;

        impl $crate::plurality_display::PluralityDisplay for $T {
            fn for_plurality(&self, n: usize) -> Cow<'static, str>{
                if n == 1 {
                    $SINGULAR
                } else {
                    $PLURAL
                }.into()
            }
        }

        impl IntoOwned for $T {
            type Owned = $T;
            fn into_owned(self) -> $T {
                self
            }
        }
    }
}
