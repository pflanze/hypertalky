use crate::plurality_display::PluralityDisplay;

/// Like ToOwned but actually implementable?
pub trait IntoOwned {
    type Owned: PluralityDisplay + 'static;
    fn into_owned(self) -> Self::Owned;
}
