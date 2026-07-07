use std::{borrow::Cow, fmt::Debug};

use crate::{
    def_plural,
    into_owned::IntoOwned,
    matches::{MatchItem, Matches},
    plurality_display::PluralityDisplay,
};

def_plural!(PredicateMatches = "predicate match", "predicate matches");
def_plural!(Chars = "char", "chars");

#[derive(Debug, Clone)]
pub struct StringMatchDesc<'t> {
    pattern: Cow<'t, str>,
}

impl<'t> IntoOwned for StringMatchDesc<'t> {
    type Owned = StringMatchDesc<'static>;

    fn into_owned(self) -> Self::Owned {
        let Self { pattern } = self;
        StringMatchDesc {
            pattern: pattern.into_owned().into(),
        }
    }
}

impl PluralityDisplay for StringMatchDesc<'static> {
    fn for_plurality(&self, n: usize) -> Cow<'static, str> {
        let Self { pattern } = self;
        let es = if n == 1 { "" } else { "es" };
        format!("{pattern:?} string match{es}").into()
    }
}

/// A slice of original input with positions in ther
#[derive(Debug, Clone)]
pub struct Selection<'t> {
    /// Always the full original input
    pub(crate) full: &'t str,
    pub(crate) from: usize,
    pub(crate) to: usize,
    /// How many narrowing steps have been done to reach this slice
    /// (for `debug` and error reporting)
    pub(crate) step: u32,
}

impl<'t> From<&'t str> for Selection<'t> {
    fn from(value: &'t str) -> Self {
        Selection::new(value)
    }
}

impl<'t> Selection<'t> {
    pub fn new(full: &'t str) -> Self {
        Selection {
            full,
            step: 0,
            from: 0,
            to: full.len(),
        }
    }

    pub fn debug(&self) -> &Self {
        eprintln!(
            "debug: selection after step {}: {}..{} = {:?}",
            self.step,
            self.from,
            self.to,
            self.as_slice()
        );
        self
    }

    pub fn as_slice(&self) -> &'t str {
        &self.full[self.from..self.to]
    }

    /// Change self to use the `from..from` slice; maintains `full`,
    /// and adds one to the `step` counter
    pub fn to_empty(&self) -> Self {
        Self {
            full: self.full,
            from: self.from,
            to: self.from,
            step: self.step + 1,
        }
    }

    pub fn string_matches<'d>(
        &self,
        delimiter: &'d str,
    ) -> Matches<
        't,
        StringMatchDesc<'d>,
        DelimiterMatchItem,
        impl Iterator<Item = DelimiterMatchItem> + Clone + use<'d, 't>,
    > {
        let Selection {
            full: _,
            step: _,
            from,
            to: _,
        } = self;
        let from = *from;
        Matches {
            parent: self.clone(),
            desc: StringMatchDesc {
                pattern: delimiter.into(),
            },
            items: self
                .as_slice()
                .match_indices(delimiter)
                .map(move |(i, matched_str)| DelimiterMatchItem {
                    start_pos: from + i,
                    end_pos: from + i + matched_str.len(),
                }),
        }
    }

    pub fn predicate_matches<P: Fn(char) -> bool + Clone>(
        &self,
        predicate: P,
    ) -> Matches<
        't,
        PredicateMatches,
        DelimiterMatchItem,
        impl Iterator<Item = DelimiterMatchItem> + Clone + use<'t, P>,
    > {
        let Selection {
            full: _,
            step: _,
            from,
            to: _,
        } = self;
        let from = *from;
        Matches {
            parent: self.clone(),
            desc: PredicateMatches,
            items: self
                .as_slice()
                .match_indices(predicate)
                .map(move |(i, matched_str)| DelimiterMatchItem {
                    start_pos: from + i,
                    end_pos: from + i + matched_str.len(),
                }),
        }
    }

    pub fn chars(
        &self,
    ) -> Matches<'t, Chars, CharMatchItem, impl Iterator<Item = CharMatchItem> + Clone + use<'t>>
    {
        let from = self.from;
        Matches {
            parent: self.clone(),
            desc: Chars,
            items: self
                .as_slice()
                .char_indices()
                .map(move |(i, _c)| CharMatchItem { pos: i + from }),
        }
    }
}

#[derive(Clone)]
pub struct CharMatchItem {
    pos: usize,
}

impl MatchItem for CharMatchItem {
    fn position_for_region_starts(&self) -> usize {
        self.pos
    }

    fn position_for_region_ends(&self) -> usize {
        self.pos
    }
}

#[derive(Clone)]
pub struct DelimiterMatchItem {
    /// where the delimiter starts
    start_pos: usize,
    /// where the delimiter ends
    end_pos: usize,
}

impl MatchItem for DelimiterMatchItem {
    fn position_for_region_starts(&self) -> usize {
        self.end_pos
    }

    fn position_for_region_ends(&self) -> usize {
        self.start_pos
    }
}
