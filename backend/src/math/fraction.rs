use num_rational::BigRational;
use num_bigint::BigInt;
use num_traits::{One, Zero, Signed};
use serde::{Deserialize, Serialize};

/// Wrapper around BigRational for faraidh calculations
/// Always uses exact fraction arithmetic to avoid floating-point errors
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Fraction {
    #[serde(skip)]
    inner: BigRational,
}

impl Fraction {
    /// Create a new fraction from numerator and denominator
    pub fn new(numerator: i64, denominator: i64) -> Self {
        Self {
            inner: BigRational::new(BigInt::from(numerator), BigInt::from(denominator)),
        }
    }

    /// Create a fraction from BigInt numerator and denominator
    pub fn from_bigint(numerator: BigInt, denominator: BigInt) -> Self {
        Self {
            inner: BigRational::new(numerator, denominator),
        }
    }

    /// Create a fraction representing zero
    pub fn zero() -> Self {
        Self {
            inner: BigRational::zero(),
        }
    }

    /// Create a fraction representing one
    pub fn one() -> Self {
        Self {
            inner: BigRational::one(),
        }
    }

    /// Get numerator reference
    pub fn numerator(&self) -> &BigInt {
        self.inner.numer()
    }

    /// Get denominator reference
    pub fn denominator(&self) -> &BigInt {
        self.inner.denom()
    }

    /// Add two fractions
    pub fn add(&self, other: &Fraction) -> Fraction {
        Fraction {
            inner: &self.inner + &other.inner,
        }
    }

    /// Subtract another fraction
    pub fn sub(&self, other: &Fraction) -> Fraction {
        Fraction {
            inner: &self.inner - &other.inner,
        }
    }

    /// Multiply two fractions
    pub fn mul(&self, other: &Fraction) -> Fraction {
        Fraction {
            inner: &self.inner * &other.inner,
        }
    }

    /// Divide by another fraction
    pub fn div(&self, other: &Fraction) -> Fraction {
        Fraction {
            inner: &self.inner / &other.inner,
        }
    }

    /// Check if fraction is zero
    pub fn is_zero(&self) -> bool {
        self.inner.is_zero()
    }

    /// Check if fraction is one
    pub fn is_one(&self) -> bool {
        self.inner.is_one()
    }

    /// Check if fraction is positive
    pub fn is_positive(&self) -> bool {
        self.inner.is_positive()
    }

    /// Check if fraction is negative
    pub fn is_negative(&self) -> bool {
        self.inner.is_negative()
    }

    /// Convert to f64 for display purposes only
    /// WARNING: Should never be used for calculations
    pub fn to_f64(&self) -> f64 {
        let num = self.numerator().to_string().parse::<f64>().unwrap_or(0.0);
        let den = self.denominator().to_string().parse::<f64>().unwrap_or(1.0);
        if den == 0.0 {
            0.0
        } else {
            num / den
        }
    }

    /// Format as fraction string (e.g., "1/2", "2/3")
    pub fn to_fraction_string(&self) -> String {
        format!("{}/{}", self.numerator(), self.denominator())
    }

    /// Format as decimal string with specified precision
    pub fn to_decimal_string(&self, precision: usize) -> String {
        format!("{:.prec$}", self.to_f64(), prec = precision)
    }

    /// Reduce fraction to simplest form
    pub fn reduced(&self) -> Fraction {
        Fraction {
            inner: self.inner.to_owned(),
        }
        // BigRational is always in reduced form
    }
}

impl Default for Fraction {
    fn default() -> Self {
        Self::zero()
    }
}

impl From<BigRational> for Fraction {
    fn from(value: BigRational) -> Self {
        Self { inner: value }
    }
}

impl From<(i64, i64)> for Fraction {
    fn from((num, den): (i64, i64)) -> Self {
        Self::new(num, den)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== TC-FRAC-001: Fraction Addition ====================
    #[test]
    fn test_fraction_creation() {
        let half = Fraction::new(1, 2);
        assert_eq!(half.to_fraction_string(), "1/2");
        assert_eq!(half.numerator().to_string(), "1");
        assert_eq!(half.denominator().to_string(), "2");
    }

    #[test]
    fn test_fraction_addition() {
        // TC-FRAC-001: Verify 1/2 + 1/3 = 5/6
        let half = Fraction::new(1, 2);
        let third = Fraction::new(1, 3);
        let sum = half.add(&third);
        assert_eq!(sum.to_fraction_string(), "5/6");
        assert_eq!(sum.numerator().to_string(), "5");
        assert_eq!(sum.denominator().to_string(), "6");
    }

    #[test]
    fn test_fraction_addition_quarter() {
        let half = Fraction::new(1, 2);
        let quarter = Fraction::new(1, 4);
        let result = half.add(&quarter);
        assert_eq!(result.to_fraction_string(), "3/4");
    }

    #[test]
    fn test_fraction_addition_whole() {
        let half = Fraction::new(1, 2);
        let one = Fraction::one();
        let result = half.add(&one);
        assert_eq!(result.to_fraction_string(), "3/2");
    }

    // ==================== TC-FRAC-002: Fraction Multiplication ====================
    #[test]
    fn test_fraction_multiplication() {
        // TC-FRAC-002: Verify 2/3 × 3/4 = 1/2
        let two_thirds = Fraction::new(2, 3);
        let three_quarters = Fraction::new(3, 4);
        let product = two_thirds.mul(&three_quarters);
        assert_eq!(product.to_fraction_string(), "1/2");
        assert_eq!(product.numerator().to_string(), "1");
        assert_eq!(product.denominator().to_string(), "2");
    }

    #[test]
    fn test_fraction_multiplication_simple() {
        let half = Fraction::new(1, 2);
        let third = Fraction::new(1, 3);
        let result = half.mul(&third);
        assert_eq!(result.to_fraction_string(), "1/6");
    }

    #[test]
    fn test_fraction_multiplication_by_one() {
        let half = Fraction::new(1, 2);
        let one = Fraction::one();
        let result = half.mul(&one);
        assert_eq!(result.to_fraction_string(), "1/2");
    }

    #[test]
    fn test_fraction_multiplication_by_zero() {
        let half = Fraction::new(1, 2);
        let zero = Fraction::zero();
        let result = half.mul(&zero);
        assert!(result.is_zero());
    }

    // ==================== TC-FRAC-003: Fraction Reduction ====================
    #[test]
    fn test_fraction_reduction() {
        // TC-FRAC-003: Verify 4/8 reduces to 1/2
        let fraction = Fraction::new(4, 8);
        // BigRational automatically reduces, so this should be 1/2
        assert_eq!(fraction.to_fraction_string(), "1/2");
        assert_eq!(fraction.numerator().to_string(), "1");
        assert_eq!(fraction.denominator().to_string(), "2");
    }

    #[test]
    fn test_fraction_reduction_complex() {
        // 6/9 should reduce to 2/3
        let fraction = Fraction::new(6, 9);
        assert_eq!(fraction.to_fraction_string(), "2/3");
    }

    #[test]
    fn test_fraction_already_reduced() {
        // 1/3 is already in lowest terms
        let fraction = Fraction::new(1, 3);
        let reduced = fraction.reduced();
        assert_eq!(reduced.to_fraction_string(), "1/3");
    }

    // ==================== TC-FRAC-004: Comparison Operations ====================
    #[test]
    fn test_fraction_comparison() {
        // TC-FRAC-004: Verify fraction comparison
        let half = Fraction::new(1, 2);
        let third = Fraction::new(1, 3);
        let two_thirds = Fraction::new(2, 3);

        // half < two_thirds
        assert!(half < two_thirds);
        assert!(!(two_thirds < half));

        // half == half
        assert_eq!(half, Fraction::new(1, 2));

        // third < half
        assert!(third < half);
        assert!(half > third);
    }

    #[test]
    fn test_fraction_equality() {
        let half1 = Fraction::new(1, 2);
        let half2 = Fraction::new(2, 4); // Same value, different representation
        assert_eq!(half1, half2);
    }

    #[test]
    fn test_fraction_is_zero() {
        let zero = Fraction::zero();
        assert!(zero.is_zero());

        let non_zero = Fraction::new(1, 1000);
        assert!(!non_zero.is_zero());
    }

    #[test]
    fn test_fraction_is_one() {
        let one = Fraction::new(1, 1);
        assert!(one.is_one());

        let two_halves = Fraction::new(2, 2);
        assert!(two_halves.is_one());

        let non_one = Fraction::new(1, 2);
        assert!(!non_one.is_one());
    }

    #[test]
    fn test_fraction_is_positive() {
        let half = Fraction::new(1, 2);
        assert!(half.is_positive());

        let zero = Fraction::zero();
        assert!(!zero.is_positive());
    }

    // ==================== Additional Fraction Tests ====================
    #[test]
    fn test_fraction_subtraction() {
        let half = Fraction::new(1, 2);
        let quarter = Fraction::new(1, 4);
        let result = half.sub(&quarter);
        assert_eq!(result.to_fraction_string(), "1/4");
    }

    #[test]
    fn test_fraction_division() {
        let half = Fraction::new(1, 2);
        let quarter = Fraction::new(1, 4);
        let result = half.div(&quarter);
        assert_eq!(result.to_fraction_string(), "2/1");
    }

    #[test]
    fn test_fraction_division_by_half() {
        let one = Fraction::one();
        let half = Fraction::new(1, 2);
        let result = one.div(&half);
        assert_eq!(result.to_fraction_string(), "2/1");
    }

    #[test]
    fn test_fraction_to_f64() {
        let half = Fraction::new(1, 2);
        assert!((half.to_f64() - 0.5).abs() < 0.0001);

        let third = Fraction::new(1, 3);
        assert!((third.to_f64() - 0.333333).abs() < 0.0001);
    }

    #[test]
    fn test_fraction_to_decimal_string() {
        let half = Fraction::new(1, 2);
        assert_eq!(half.to_decimal_string(2), "0.50");

        let third = Fraction::new(1, 3);
        assert_eq!(third.to_decimal_string(4), "0.3333");
    }

    #[test]
    fn test_fraction_from_tuple() {
        let frac: Fraction = (1, 2).into();
        assert_eq!(frac.to_fraction_string(), "1/2");
    }

    #[test]
    fn test_fraction_default() {
        let frac: Fraction = Default::default();
        assert!(frac.is_zero());
    }

    // ==================== Faraidh-Specific Fractions ====================
    #[test]
    fn test_faraidh_one_half() {
        let half = Fraction::new(1, 2);
        assert_eq!(half.to_fraction_string(), "1/2");
    }

    #[test]
    fn test_faraidh_one_third() {
        let third = Fraction::new(1, 3);
        assert_eq!(third.to_fraction_string(), "1/3");
    }

    #[test]
    fn test_faraidh_two_thirds() {
        let two_thirds = Fraction::new(2, 3);
        assert_eq!(two_thirds.to_fraction_string(), "2/3");
    }

    #[test]
    fn test_faraidh_one_sixth() {
        let sixth = Fraction::new(1, 6);
        assert_eq!(sixth.to_fraction_string(), "1/6");
    }

    #[test]
    fn test_faraidh_one_eighth() {
        let eighth = Fraction::new(1, 8);
        assert_eq!(eighth.to_fraction_string(), "1/8");
    }

    #[test]
    fn test_faraidh_one_fourth() {
        let fourth = Fraction::new(1, 4);
        assert_eq!(fourth.to_fraction_string(), "1/4");
    }

    #[test]
    fn test_complex_faraidh_calculation() {
        // Example: 1/4 + 1/6 + 1/6 + 2/3 = 5/4 (aul case)
        let fourth = Fraction::new(1, 4);
        let sixth1 = Fraction::new(1, 6);
        let sixth2 = Fraction::new(1, 6);
        let two_thirds = Fraction::new(2, 3);

        let total = fourth.add(&sixth1).add(&sixth2).add(&two_thirds);
        assert_eq!(total.to_fraction_string(), "5/4");

        // Verify as f64
        assert!((total.to_f64() - 1.25).abs() < 0.0001);
    }
}
