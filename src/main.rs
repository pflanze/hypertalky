fn main() {
    let filecontents = "0001;20260702;123.45
0001;20260402;123.45
0001;202ä0402;123.45
";
    let res: Vec<_> = filecontents
        .split('\n')
        .flat_map(|line| line.split(';').nth(1)?.get(4..6))
        .collect();
    dbg!(res);
}
