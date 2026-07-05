use std::{
    borrow::Cow,
    fmt::Debug,
    ops::{Range, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive},
};

use anyhow::Result;

trait PluralityDisplay: Debug + Sync + Send {
    fn for_plurality(&self, n: usize) -> Cow<'static, str>;
}

impl PluralityDisplay for String {
    fn for_plurality(&self, _n: usize) -> Cow<'static, str> {
        self.clone().into()
    }
}

macro_rules! def_plural {
    { $T:tt = $SINGULAR:expr, $PLURAL:expr } => {
        #[derive(Debug, Clone)]
        struct $T;

        impl PluralityDisplay for $T {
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

def_plural!(PredicateMatches = "predicate match", "predicate matches");
def_plural!(Chars = "char", "chars");

#[derive(Debug, Clone)]
struct StringMatchDesc<'t> {
    pattern: Cow<'t, str>,
}

/// Like ToOwned but actually implementable?
trait IntoOwned {
    type Owned: PluralityDisplay + 'static;
    fn into_owned(self) -> Self::Owned;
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
struct OurSlice<'t> {
    /// Always the full original input
    full: &'t str,
    from: usize,
    to: usize,
    /// How many narrowing steps have been done to reach this slice
    /// (for `debug` and error reporting)
    step: u32,
}

impl<'t> From<&'t str> for OurSlice<'t> {
    fn from(value: &'t str) -> Self {
        OurSlice::new(value)
    }
}

impl<'t> OurSlice<'t> {
    fn new(full: &'t str) -> Self {
        OurSlice {
            full,
            step: 0,
            from: 0,
            to: full.len(),
        }
    }

    fn debug(&self) -> &Self {
        eprintln!(
            "debug: selection after step {}: {}..{} = {:?}",
            self.step,
            self.from,
            self.to,
            self.as_slice()
        );
        self
    }

    fn as_slice(&self) -> &'t str {
        &self.full[self.from..self.to]
    }

    fn string_matches<'d>(
        &self,
        delimiter: &'d str,
    ) -> Matches<
        't,
        StringMatchDesc<'d>,
        DelimiterMatchItem,
        impl Iterator<Item = DelimiterMatchItem> + Clone + use<'d, 't>,
    > {
        let OurSlice {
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

    fn predicate_matches<P: Fn(char) -> bool + Clone>(
        &self,
        predicate: P,
    ) -> Matches<
        't,
        PredicateMatches,
        DelimiterMatchItem,
        impl Iterator<Item = DelimiterMatchItem> + Clone + use<'t, P>,
    > {
        let OurSlice {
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

    fn chars(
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

#[derive(Debug, Clone)]
struct Matches<'t, D, MI: MatchItem, I: Iterator<Item = MI> + Clone> {
    parent: OurSlice<'t>,
    desc: D,
    items: I,
}

trait MatchItem: Clone {
    /// For char, it includes the char; for delimiters, it excludes the delimiter.
    fn position_for_region_starts(&self) -> usize;

    /// Ditto
    fn position_for_region_ends(&self) -> usize;
}

#[derive(Clone)]
struct CharMatchItem {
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
struct DelimiterMatchItem {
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

#[derive(Debug, thiserror::Error)]
#[error("failure to capture the {capture_range} area{} out of {num_matches} found {} after step {step}",
        if capture_range.len_for_plurality() == 1 { "" } else {"s"},
        desc.for_plurality(*num_matches)
)]
pub struct CaptureFailure {
    desc: Box<dyn PluralityDisplay>,
    step: u32,
    capture_range: CaptureRange,
    num_matches: usize,
}

#[derive(Debug, thiserror::Error, Clone)]
pub enum CaptureRange {
    #[error("{0:?}")]
    Range(Range<usize>),
    #[error("{0:?}")]
    RangeInclusive(RangeInclusive<usize>),
    #[error("..")]
    RangeFull(RangeFull),
    #[error("{0:?}")]
    RangeFrom(RangeFrom<usize>),
    #[error("{0:?}")]
    RangeTo(RangeTo<usize>),
    #[error("{0:?}")]
    RangeToInclusive(RangeToInclusive<usize>),
    #[error("#{0}")]
    Nth(usize),
}

// The `#[from]` syntax of thiserror does not work for ranges because
// they don't implement Error, and additionally deriving
// `derive_more::From` leads to conflicting implementations, thus
// define those manually via helper macro.
macro_rules! impl_from_for_capture_range {
    { $N:tt $($A:tt)* } => {
        impl From<$N$($A)*> for CaptureRange {
            fn from(value: $N$($A)*) -> Self {
                CaptureRange::$N(value)
            }
        }
    }
}

impl_from_for_capture_range!(Range<usize>);
impl_from_for_capture_range!(RangeInclusive<usize>);
impl_from_for_capture_range!(RangeFull);
impl_from_for_capture_range!(RangeFrom<usize>);
impl_from_for_capture_range!(RangeTo<usize>);
impl_from_for_capture_range!(RangeToInclusive<usize>);

impl From<usize> for CaptureRange {
    fn from(value: usize) -> Self {
        CaptureRange::Nth(value)
    }
}

impl CaptureRange {
    // The (inclusive, exclusive) bounds; yes, this does disallow
    // capturing usize elements! I don'think we care? It does return
    // `None` in that case.
    fn bounds(&self) -> Option<(Option<usize>, Option<usize>)> {
        match self {
            CaptureRange::Range(r) => Some((Some(r.start), Some(r.end))),
            CaptureRange::RangeInclusive(r) => {
                Some((Some(*r.start()), Some(r.end().checked_add(1)?)))
            }
            CaptureRange::RangeFull(_) => Some((None, None)),
            CaptureRange::RangeFrom(r) => Some((Some(r.start), None)),
            CaptureRange::RangeTo(r) => Some((None, Some(r.end))),
            CaptureRange::RangeToInclusive(r) => Some((None, Some(r.end.checked_add(1)?))),
            CaptureRange::Nth(n) => Some((Some(*n), Some(n.checked_add(1)?))),
        }
    }

    /// Only len 1 is definitely correct, all other lengths are just
    /// good enough to use for falling away from the singular wording
    fn len_for_plurality(&self) -> usize {
        if let Some((start, end)) = self.bounds() {
            let start = start.unwrap_or(0);
            if let Some(end) = end {
                end - start
            } else {
                // "indetermined number"
                999
            }
        } else {
            // "(overflow calculating)"
            999
        }
    }
}

impl<'t, D: PluralityDisplay + IntoOwned, MI: MatchItem, I: Iterator<Item = MI> + Clone + 't>
    Matches<'t, D, MI, I>
{
    /// Capture one or more sections from `Matches` as a new `OurSlice`
    pub fn capture<R>(self, capture_range: R) -> Result<OurSlice<'t>, CaptureFailure>
    where
        CaptureRange: From<R>,
    {
        let Matches {
            parent,
            desc,
            items,
        } = self;

        let capture_range = CaptureRange::from(capture_range);
        let (start, end) = capture_range.bounds().ok_or_else(|| CaptureFailure {
            desc: Box::new(format!(
                "number overflow calculating the exclusive range end while {}",
                desc.for_plurality(items.clone().count())
            )),
            step: parent.step,
            capture_range: capture_range.clone(),
            num_matches: 999,
        })?;

        if let Some(start) = start {
            Self::capture_from_start_of(parent, desc, capture_range, items.skip(start), start, end)
        } else {
            Self::capture_from_start_of(parent, desc, capture_range, items, 0, end)
        }
    }

    fn capture_from_start_of<I2: Iterator<Item = MI> + Clone + 't>(
        parent: OurSlice<'t>,
        desc: D,
        capture_range: CaptureRange,
        mut found_delimiters: I2,
        start: usize,
        end: Option<usize>,
    ) -> Result<OurSlice<'t>, CaptureFailure> {
        if let Some(start_item) = found_delimiters.next() {
            if let Some(end) = end {
                // end_item is never the start_item! Two items are
                // needed to provide a span! (XX unless we fall back
                // to the end of input? But why not treat #0 as start
                // of input to the first, too, should we?)
                let mut i = start + 1;
                // -1 because we already took off the first match with next()
                let how_many_to_skip = end - start - 1;
                'outer: {
                    for _ in 0..how_many_to_skip {
                        if let Some(_) = found_delimiters.next() {
                        } else {
                            break 'outer;
                        }
                        i += 1;
                    }

                    if let Some(end_item) = found_delimiters.next() {
                        return Ok(OurSlice {
                            full: parent.full,
                            step: parent.step + 1,
                            from: start_item.position_for_region_starts(),
                            to: end_item.position_for_region_ends(),
                        });
                    }
                }
                return Err(CaptureFailure {
                    desc: Box::new(desc.into_owned()),
                    step: parent.step,
                    capture_range: capture_range.clone(),
                    num_matches: i,
                });
            } else {
                if let Some(end_item) = found_delimiters.last() {
                    Ok(OurSlice {
                        full: parent.full,
                        step: parent.step + 1,
                        from: start_item.position_for_region_starts(),
                        to: end_item.position_for_region_ends(),
                    })
                } else {
                    // XX take position of start_item as end position as
                    // well? Can't. Or take the end of the input?
                    Err(CaptureFailure {
                        desc: Box::new(desc.into_owned()),
                        step: parent.step,
                        capture_range: capture_range.clone(),
                        num_matches: start + 1,
                    })
                }
            }
        } else {
            // XXX but 0..0 or so?
            Err(CaptureFailure {
                desc: Box::new(desc.into_owned()),
                step: parent.step,
                capture_range: capture_range.clone(),
                num_matches: 0,
            })
        }
    }
}

fn doit<'t>(filecontents: &'t OurSlice<'t>) -> Result<()> {
    let res = filecontents
        .debug()
        .string_matches("\n")
        .capture(0)?
        .debug()
        .string_matches(";")
        .capture(0)?
        .debug()
        .chars()
        .capture(4..6)?;

    dbg!(res.as_slice());

    let res = filecontents
        .string_matches("\n")
        .capture(1..)?
        .debug()
        .predicate_matches(|c: char| c.is_ascii_digit())
        .capture(3..=10)?;

    dbg!(res.as_slice());
    Ok(())
}

fn main() -> Result<()> {
    let filecontents = "0001;20260702;123.45
0002;20260402;123.45
00034;202ä0402;123.45
";
    let filecontents = OurSlice::from(filecontents);
    doit(&filecontents)?;
    Ok(())
}
