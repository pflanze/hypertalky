// struct Slice<'t>{
//     slice: &'t str,
//     position: Position,
// }

use std::ops::Range;

use derive_more::From;

/// A slice of original input with positions in ther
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

#[derive(From)]
enum Delimiter<'t, F: Fn(char) -> bool> {
    Predicate(#[from] F),
    String(#[from] &'t str),
    Chars,
    // Regex( ),
}

impl<'t> OurSlice<'t> {
    fn new(full: &'t str) -> Self {
        OurSlice {
            full,
            from: 0,
            to: full.len(),
        }
    }

    fn as_slice(&self) -> &str {
        &self.full[self.from..self.to]
    }

    fn string_matches(&self, delimiter: &str) -> impl Iterator<Item = (usize, &str)> {
        let OurSlice {
            full: _,
            from,
            to: _,
        } = self;
        self.as_slice()
            .match_indices(delimiter)
            .map(move |(i, matched_str)| (from + i, matched_str))
    }

    fn predicate_matches(
        &self,
        predicate: impl Fn(char) -> bool,
    ) -> impl Iterator<Item = (usize, &str)> {
        let OurSlice {
            full: _,
            from,
            to: _,
        } = self;
        self.as_slice()
            .match_indices(predicate)
            .map(move |(i, matched_str)| (from + i, matched_str))
    }

    fn match_range(&self, delimiter: &str, range: Range<usize>) -> Self {
        let OurSlice { full, from, to } = self;
        let Range { start, end } = range;
        let mut found_delimiters = self.string_matches(delimiter);
        if let Some((found_start, found_str)) = found_delimiters.next() {
            // -1 because we already took off the first match with next()
            let how_many_to_skip = end - start - 1;
            if let Some((found_end, _)) = found_delimiters.nth(how_many_to_skip) {
                dbg!((from, to, found_start, found_end));
                return OurSlice {
                    full,
                    from: from + found_start + found_str.len(),
                    to: from + found_end,
                };
            }
        }
        todo!()
    }

    fn chars_range(&self, range: Range<usize>) -> Self {
        let OurSlice { full, from, to } = self;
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

fn free_split() {}

fn main() {
    let filecontents = "0001;20260702;123.45
0001;20260402;123.45
0001;202ä0402;123.45
";
    let filecontents = OurSlice::from(filecontents);
    let res = filecontents
        .match_range("\n".into(), 1..2)
        .match_range(";".into(), 1..2)
        .chars_range(4..6);
    // .get_char(

    // .flat_map(|line| line.split(';').nth(1)?.get(4..6))
    // .collect();
    dbg!(res.as_slice());
}
