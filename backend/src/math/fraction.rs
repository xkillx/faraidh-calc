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

    #[test]
    fn test_fraction_creation() {
        let half = Fraction::new(1, 2);
        assert_eq!(half.to_fraction_string(), "1/2");
    }

    #[test]
    fn test_fraction_addition() {
        let half = Fraction::new(1, 2);
        let quarter = Fraction::new(1, 4);
        let result = half.add(&quarter);
        assert_eq!(result.to_fraction_string(), "3/4");
    }

    #[test]
    fn test_fraction_subtraction() {
        let half = Fraction::new(1, 2);
        let quarter = Fraction::new(1, 4);
        let result = half.sub(&quarter);
        assert_eq!(result.to_fraction_string(), "1/4");
    }

    #[test]
    fn test_fraction_multiplication() {
        let half = Fraction::new(1, 2);
        let third = Fraction::new(1, 3);
        let result = half.mul(&third);
        assert_eq!(result.to_fraction_string(), "1/6");
    }

    #[test]
    fn test_fraction_division() {
        let half = Fraction::new(1, 2);
        let quarter = Fraction::new(1, 4);
        let result = half.div(&quarter);
        assert_eq!(result.to_fraction_string(), "2/1");
    }

    #[test]
    fn test_fraction_one() {
        let one = Fraction::one();
        assert_eq!(one.to_fraction_string(), "1/1");
    }

    #[test]
    fn test_fraction_zero() {
        let zero = Fraction::zero();
        assert!(zero.is_zero());
    }
}
