// A missing year costs eight points, up to half the score. Unknown seniority is unpenalized.
pub fn fit(matched: u64, listed: u64, missing_years: u64) -> u64 {
    if listed == 0 {
        return 0;
    }
    (100 * matched / listed).saturating_sub((missing_years * 8).min(50))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn penalizes_gaps_without_underflow() {
        assert_eq!(fit(3, 4, 1), 67);
        assert_eq!(fit(1, 8, 5), 0);
        assert_eq!(fit(0, 0, 0), 0);
    }
}
