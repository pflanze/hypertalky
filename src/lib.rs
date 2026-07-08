pub mod into_owned;
pub mod matches;
pub mod plurality_display;
pub mod selection;

pub use matches::CaptureFailure;
pub use selection::Selection;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t_() -> Result<(), CaptureFailure> {
        let t: Selection = "Color 6 is hue 9, I'll bet 300 quid!".into();

        let m = t.predicate_matches(|c| c.is_ascii_digit());
        assert_eq!(m.capture(0..1)?.as_slice(), " is hue ");
        assert_eq!(m.capture(0..=1)?.as_slice(), " is hue 9, I'll bet ");
        assert_eq!(m.capture(0)?.as_slice(), " is hue ");
        assert_eq!(m.capture(1)?.as_slice(), ", I'll bet ");
        assert_eq!(m.capture(1..=1)?.as_slice(), ", I'll bet ");
        assert_eq!(m.capture(2)?.as_slice(), "");

        let s = m.capture(1..=1)?;
        assert_eq!(s.as_slice(), ", I'll bet ");
        let cs = s.chars();
        assert_eq!(cs.capture(0)?.as_slice(), ",");
        assert_eq!(cs.capture(1)?.as_slice(), " ");
        assert_eq!(cs.capture(2..6)?.as_slice(), "I'll");
        assert_eq!(cs.capture(2..2)?.as_slice(), "");
        assert_eq!(cs.capture(..2)?.as_slice(), ", ");
        assert_eq!(cs.capture(..=2)?.as_slice(), ", I");

        Ok(())
    }
}
