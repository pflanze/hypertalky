# HyperTalk-alike text selection library

The idea is to drill down a string iteratively until one gets the
piece of information one wants. 

Andreas' examples:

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

This (currently) only supports retrieving *one* string (e.g. a month
value in a particular CSV field in a particular line), in fact that
appears to be the defining feature. To get more occurrences of such a
string, e.g. in another line, one would have to run the full query
again with different parameters (there is an obvious performance
implications in this, which we don't currently know how to solve).

It is currently also unfinished: there is one `todo!()` left in the
code, and there are some bugs with the handling of ranges in
`capture()`.

The `debug()` method is totally optional, it does not change anything
in the query, but just prints a line to stderr showing the current
string selection.
