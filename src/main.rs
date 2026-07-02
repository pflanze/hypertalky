use std::ops::Range;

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

    fn debug(self) -> Self {
        eprintln!("debug: {}..{} = {:?}", self.from, self.to, self.as_slice());
        self
    }

    fn as_slice(&self) -> &'t str {
        &self.full[self.from..self.to]
    }

    fn string_matches(
        &self,
        delimiter: &'t str,
    ) -> (Self, impl Iterator<Item = DelimiterMatchItem> + use<'t>) {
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
                .map(move |(i, matched_str)| DelimiterMatchItem {
                    start_pos: from + i,
                    end_pos: from + i + matched_str.len(),
                }),
        )
    }

    fn predicate_matches<P: Fn(char) -> bool>(
        &self,
        predicate: P,
    ) -> (Self, impl Iterator<Item = DelimiterMatchItem> + use<'t, P>) {
        let OurSlice {
            full: _,
            from,
            to: _,
        } = self;
        let from = *from;
        (
            self.clone(),
            self.as_slice()
                .match_indices(predicate)
                .map(move |(i, matched_str)| DelimiterMatchItem {
                    start_pos: from + i,
                    end_pos: from + i + matched_str.len(),
                }),
        )
    }

    fn chars(&self) -> (Self, impl Iterator<Item = CharMatchItem> + use<'t>) {
        let from = self.from;
        (
            self.clone(),
            self.as_slice()
                .char_indices()
                .map(move |(i, _c)| CharMatchItem { pos: i + from }),
        )
    }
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

trait Capture<'t> {
    fn capture(self, range: Range<usize>) -> OurSlice<'t>;
}

impl<'t, MI: MatchItem, I: Iterator<Item = MI> + 't> Capture<'t> for (OurSlice<'t>, I) {
    fn capture(self, range: Range<usize>) -> OurSlice<'t> {
        let Range { start, end } = range;
        let (parent, mut found_delimiters) = self;
        if let Some(start_item) = found_delimiters.next() {
            // -1 because we already took off the first match with next()
            let how_many_to_skip = end - start - 1;
            if let Some(end_item) = found_delimiters.nth(how_many_to_skip) {
                return OurSlice {
                    full: parent.full,
                    from: start_item.position_for_region_starts(),
                    to: end_item.position_for_region_ends(),
                };
            }
        }

        todo!()
    }
}

fn doit<'t>(filecontents: &'t OurSlice<'t>) {
    let res = filecontents
        .string_matches("\n")
        .capture(1..2)
        .debug()
        .string_matches(";")
        .capture(1..2)
        .debug()
        .chars()
        .capture(4..6);

    dbg!(res.as_slice());
}

fn main() {
    let filecontents = "0001;20260702;123.45
0001;20260402;123.45
0001;202ä0402;123.45
";
    let filecontents = OurSlice::from(filecontents);
    doit(&filecontents);
}
