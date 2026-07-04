use std::ops::{
    Bound, Range, RangeBounds, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive,
};

use anyhow::Result;

struct StringMatchDesc<'t> {
    desc: &'static str,
    pattern: &'t str,
}

impl<'t> ToString for StringMatchDesc<'t> {
    fn to_string(&self) -> String {
        let Self { desc, pattern } = self;
        format!("{pattern:?} {desc}")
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

    fn string_matches(
        &self,
        delimiter: &'t str,
    ) -> Matches<
        't,
        StringMatchDesc<'t>,
        DelimiterMatchItem,
        impl Iterator<Item = DelimiterMatchItem> + use<'t>,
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
                desc: "string match(es)",
                pattern: delimiter,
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

    fn predicate_matches<P: Fn(char) -> bool>(
        &self,
        predicate: P,
    ) -> Matches<
        't,
        &'static str,
        DelimiterMatchItem,
        impl Iterator<Item = DelimiterMatchItem> + use<'t, P>,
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
            desc: "predicate match(es)",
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
    ) -> Matches<'t, &'static str, CharMatchItem, impl Iterator<Item = CharMatchItem> + use<'t>>
    {
        let from = self.from;
        Matches {
            parent: self.clone(),
            desc: "chars",
            items: self
                .as_slice()
                .char_indices()
                .map(move |(i, _c)| CharMatchItem { pos: i + from }),
        }
    }
}

struct Matches<'t, D: ToString, MI: MatchItem, I: Iterator<Item = MI>> {
    parent: OurSlice<'t>,
    desc: D,
    items: I,
}

trait MatchItem {
    /// For char, it includes the char; for delimiters, it excludes the delimiter.
    fn position_for_region_starts(&self) -> usize;

    /// Ditto
    fn position_for_region_ends(&self) -> usize;
}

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
#[error("failure to capture {range} {desc} after step {step}")]
pub struct CaptureFailure {
    desc: String,
    step: u32,
    range: CaptureFailureRange,
}

#[derive(Debug, thiserror::Error)]
pub enum CaptureFailureRange {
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
}

// The `#[from]` syntax of thiserror does not work for ranges because
// they don't implement Error, and additionally deriving
// `derive_more::From` leads to conflicting implementations, thus
// define those manually via helper macro.
macro_rules! impl_from_for_capture_failure_range {
    { $N:tt $($A:tt)* } => {
        impl From<$N$($A)*> for CaptureFailureRange {
            fn from(value: $N$($A)*) -> Self {
                CaptureFailureRange::$N(value)
            }
        }
    }
}

impl_from_for_capture_failure_range!(Range<usize>);
impl_from_for_capture_failure_range!(RangeInclusive<usize>);
impl_from_for_capture_failure_range!(RangeFull);
impl_from_for_capture_failure_range!(RangeFrom<usize>);
impl_from_for_capture_failure_range!(RangeTo<usize>);
impl_from_for_capture_failure_range!(RangeToInclusive<usize>);

trait Capture<'t> {
    fn capture<R>(self, range: R) -> Result<OurSlice<'t>, CaptureFailure>
    where
        R: RangeBounds<usize> + Clone,
        CaptureFailureRange: From<R>;
}

impl<'t, D: ToString, MI: MatchItem, I: Iterator<Item = MI> + 't> Capture<'t>
    for Matches<'t, D, MI, I>
{
    fn capture<R>(self, range: R) -> Result<OurSlice<'t>, CaptureFailure>
    where
        R: RangeBounds<usize> + Clone,
        CaptureFailureRange: From<R>,
    {
        fn capture_from_start<'t, D: ToString, MI: MatchItem, I: Iterator<Item = MI> + 't, R>(
            parent: OurSlice<'t>,
            desc: D,
            range: &R,
            mut found_delimiters: I,
            start: usize,
            end_bound: Bound<&usize>,
        ) -> Result<OurSlice<'t>, CaptureFailure>
        where
            R: RangeBounds<usize> + Clone,
            CaptureFailureRange: From<R>,
        {
            if let Some(start_item) = found_delimiters.next() {
                if let Some(end) = match end_bound {
                    Bound::Included(n) => Some(*n + 1),
                    Bound::Excluded(n) => Some(*n),
                    Bound::Unbounded => None,
                } {
                    // -1 because we already took off the first match with next()
                    let how_many_to_skip = end - start - 1;
                    if let Some(end_item) = found_delimiters.nth(how_many_to_skip) {
                        Ok(OurSlice {
                            full: parent.full,
                            step: parent.step + 1,
                            from: start_item.position_for_region_starts(),
                            to: end_item.position_for_region_ends(),
                        })
                    } else {
                        Err(CaptureFailure {
                            desc: desc.to_string(),
                            step: parent.step,
                            range: range.clone().into(),
                        })
                    }
                } else {
                    if let Some(end_item) = found_delimiters.last() {
                        Ok(OurSlice {
                            full: parent.full,
                            step: parent.step + 1,
                            from: start_item.position_for_region_starts(),
                            to: end_item.position_for_region_ends(),
                        })
                    } else {
                        // take position of start_item as end position as well
                        todo!()
                    }
                }
            } else {
                // XXX but 0..0 or so?
                Err(CaptureFailure {
                    desc: desc.to_string(),
                    step: parent.step,
                    range: range.clone().into(),
                })
            }
        }

        let Matches {
            parent,
            desc,
            items,
        } = self;

        if let Some(start) = match range.start_bound() {
            Bound::Included(a) => Some(a),
            Bound::Excluded(_) => unreachable!("right?"),
            Bound::Unbounded => None,
        } {
            capture_from_start(
                parent,
                desc,
                &range,
                items.skip(*start),
                *start,
                range.end_bound(),
            )
        } else {
            capture_from_start(parent, desc, &range, items, 0, range.end_bound())
        }
    }
}

fn doit<'t>(filecontents: &'t OurSlice<'t>) -> Result<()> {
    let res = filecontents
        .debug()
        .string_matches("\n")
        .capture(1..2)?
        .debug()
        .string_matches(";")
        .capture(1..2)?
        .debug()
        .chars()
        .capture(4..6)?;

    dbg!(res.as_slice());

    let res = filecontents
        .string_matches("\n")
        .capture(2..30)?
        .predicate_matches(|c: char| c.is_ascii_digit())
        .capture(3..10)?;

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
