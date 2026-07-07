use anyhow::Result;
use hypertalky::Selection;

fn doit<'t>(filecontents: &'t Selection<'t>) -> Result<()> {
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
    let filecontents = Selection::from(filecontents);
    doit(&filecontents)?;
    Ok(())
}
