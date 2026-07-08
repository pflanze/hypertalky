# HyperTalk-alike text selection library

This is a HyperTalk-inspired string matching libraray. The idea is to
drill down a string iteratively until one gets the piece of
information one wants.

## How it works in HyperTalk

Only Andreas actually knows HyperTalk. His examples:

    put 4 into x   -- let x = 4u8;
    get the width of button "OK"
    set the width of button "OK" to it +10 \

    set the itemdelimiter to ";"
    get second char of word 5 to 10 of item 3 of line x to 12 of txt

    getstr!("char 2 of word 5 to 10 of item 3 of line length of txt -1 to length of txt")

    .split(<DELIMITER>, <RANGE>).split().split() => &str

    "0001;20260702;123.45"

    02.07.2026

    get char 7 to 8 of item 2 of l + char 5 to 6 of item 2 of l +

    put item 2 of l into date

## How it (currently) works in this implementation

The defining principle of the HyperTalk feature that Andreas is
interested in appears to be to incrementally narrow a window into the
text. In particular, the user's code narrows a *single* window into
the text, i.e. there's no concept of mapping, just
narrowing. E.g. successive query steps are "split on newlines", "from
that, take the item no. `n`", "split that by ';'", "from that, take
item 2", "split that into characters", "from that take items
(i.e. characters) 4-6", which then e.g. represents the month
number.

That query could be done in a loop, where `n` above is the loop
variable. We note though that re-issuing the full query (all 3 query
steps as listed in this example) is inefficient: re-splitting the
whole text into lines just to get the next line wastes work. We will
think about how to get back efficiency later--probably by allowing to
iterate over all the items of one query level instead of selecting one
of them. (What approaches does HyperTalk offer to make it efficient?)

In the interest of composability, our API offers two contexts:

 1. `Selection`: this represents a slice of the original text; this
    type offers methods for chunking up the text, currently
    `string_matches` (split on a delimiter), `predicate_matches`
    (split on a character for which a predicate returns true), and
    `chars` (split on every character). These methods return the
    `Matches` type, described below.

    There is also a method `debug` which shows the slice of text that
    `&self` represents, and returns `&self` so that other methods can
    be chained after it (so that `debug` can be inserted before the
    other methods and removed again easily).

 2. `Matches`: this represents a sequence of sections of the text, the
    result of match methods. Offers the `capture` method which
    captures a number of sections represented by the `Matches` as a
    new `Selection`.

So, the matching methods and `capture` are called in turn, each pair
constituting one iteration of narrowing. The reason for this design is
that there might be more ways to capture, and keeping the capturing
semantics separate from the matching semantics might make the code
more composable. We'll see. But this approach means that unlike
Andreas' example of having a single method doing both as in
`.split(<DELIMITER>, <RANGE>)`, that example would be written as
`.string_matches(<DELIMITER>).capture(<RANGE>)`.

## Questions

 1. What is the reason that we have the custom slice type, `Selection`?
    Is there any reason to maintain positions relative to the original
    input? Presumably just for debugging, i.e. location tracking. But
    this should then probably be done in a way that also tracks the
    source of the text (file path or similar)? Looked at it this way,
    this becomes an orthogonal concern, no? Could implement the API for
    normal slices *and* the location-enriched slices? And proxy all
    methods on `&str` to the location-enriched types, too.

 2. We want to be able to iterate over the matches; or more precisely,
    presumably over the capturable regions? As if doing `for i in 0.. {
    matches.capture(i) }`. Two questions here:

     1. Should we move the logic to go from boundaries to regions out
        of `capture` into the matcher methods (and then make `Matches`
        into an `Iterator`)? Or add a method on `Matches` that maps it
        to an `Iterator` over regions, and change `capture` to call
        that internally?

     2. What features do we want for modifying how matches turn into regions?

         -  Optionally include the regions before the first and after the
            last match? Always both at the same time? Should there be
            empty regions if matches are at the beginning or end of the
            text?
         -  Anything else?


