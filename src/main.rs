// struct Slice<'t>{
//     slice: &'t str,
//     position: Position,
// }

use std::ops::Range;

use derive_more::From;

/// A slice of original input with positions in ther
#[derive(Debug, Clone)]
struct OurSlice<'t> {
    /// Always the full original input
    full: &'t str,
    from: usize,
    to: usize,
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
            from: 0,
            to: full.len(),
        }
    }

    fn as_slice(&self) -> &'t str {
        &self.full[self.from..self.to]
    }

    fn string_matches(
        &self,
        delimiter: &'t str,
    ) -> (Self, impl Iterator<Item = (usize, &'t str)> + use<'t>) {
        let OurSlice {
            full: _,
            from,
            to: _,
        } = self;
        let from = *from;
        (
            self.clone(),
            self.as_slice()
                .match_indices(delimiter)
                .map(move |(i, matched_str)| (from + i, matched_str)),
        )
    }

    fn predicate_matches<P: Fn(char) -> bool>(
        &self,
        predicate: P,
    ) -> impl Iterator<Item = (usize, &'t str)> + use<'t, P> {
        let OurSlice {
            full: _,
            from,
            to: _,
        } = self;
        let from = *from;
        self.as_slice()
            .match_indices(predicate)
            .map(move |(i, matched_str)| (from + i, matched_str))
    }

    // fn chars_matches(

    // )-> {
    // }

    fn match_range<'s>(&'s self, delimiter: &str, range: Range<usize>) -> Self
    where
        't: 's,
    {
        let OurSlice { full, from, to } = self;
        let Range { start, end } = range;
        let (_, mut found_delimiters) = self.string_matches(delimiter);
        if let Some((found_start, found_str)) = found_delimiters.next() {
            // -1 because we already took off the first match with next()
            let how_many_to_skip = end - start - 1;
            if let Some((found_end, _)) = found_delimiters.nth(how_many_to_skip) {
                // dbg!((from, to, found_start, found_end));
                return OurSlice {
                    full,
                    from: from + found_start + found_str.len(),
                    to: from + found_end,
                };
            }
        }
        todo!()
    }

    fn chars_range<'s>(&'s self, range: Range<usize>) -> Self
    where
        't: 's,
    {
        let OurSlice { full, from, to: _ } = self;
        let Range { start, end } = range;
        let mut positions = self.as_slice().char_indices().skip(start);
        if let Some((found_start, _)) = positions.next() {
            if let Some((found_end, _)) = positions.nth(end - start - 1) {
                return OurSlice {
                    full,
                    from: from + found_start,
                    to: from + found_end,
                };
            }
        }
        todo!()
    }
}

trait OurMatch<'t> {
    fn match_range(self, range: Range<usize>) -> OurSlice<'t>;
}

impl<'t, I: Iterator<Item = (usize, &'t str)> + 't> OurMatch<'t> for (OurSlice<'t>, I) {
    fn match_range(self, range: Range<usize>) -> OurSlice<'t> {
        let Range { start, end } = range;
        let (parent, mut found_delimiters) = self;
        if let Some((found_start, found_str)) = found_delimiters.next() {
            // -1 because we already took off the first match with next()
            let how_many_to_skip = end - start - 1;
            if let Some((found_end, _)) = found_delimiters.nth(how_many_to_skip) {
                return OurSlice {
                    full: parent.full,
                    from: found_start + found_str.len(),
                    to: found_end,
                };
            }
        }
        todo!()
    }

    // fn chars_range(&self, range: Range<usize>) -> Self {
    //     let OurSlice { full, from, to } = self;
    //     let Range { start, end } = range;
    //     let mut positions = self.as_slice().char_indices().skip(start);
    //     if let Some((found_start, _)) = positions.next() {
    //         if let Some((found_end, _)) = positions.nth(end - start - 1) {
    //             return OurSlice {
    //                 full,
    //                 from: from + found_start,
    //                 to: from + found_end,
    //             };
    //         }
    //     }
    //     todo!()
    // }
}

fn doit<'t>(filecontents: &'t OurSlice<'t>) {
    let res = filecontents
        .match_range("\n", 1..2)
        .match_range(";", 1..2)
        .chars_range(4..6);

    let res2 = filecontents
        .string_matches("\n")
        .match_range(1..2)
        .match_range(";", 1..2)
        .chars_range(4..6);

    let res3 = filecontents
        .string_matches("\n")
        .match_range(1..2)
        .string_matches(";")
        .match_range(1..2)
        .chars_range(4..6);

    dbg!(res.as_slice());
    dbg!(res2.as_slice());
    assert_eq!(res.as_slice(), res2.as_slice());
    assert_eq!(res.as_slice(), res3.as_slice());
}

fn main() {
    let filecontents = "0001;20260702;123.45
0001;20260402;123.45
0001;202ä0402;123.45
";
    let filecontents = OurSlice::from(filecontents);
    doit(&filecontents);
}
