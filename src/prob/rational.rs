//! Exact rationals and the decimal round-trip declared probabilities need.

/// Exact rational: reduced, denominator positive, i128 parts, checked ops.
///
/// Declared probabilities are recovered from the shortest decimal that
/// round-trips the parsed f64 — the decimal the TOML wrote (`0.9` → 9/10,
/// never the binary mantissa). Display renders `n` or `n/d`;
/// [`Rational::to_decimal_string`] yields an exact decimal only when the
/// reduced denominator splits into 2s and 5s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rational {
    num: i128,
    den: i128,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

impl Rational {
    pub const ZERO: Rational = Rational { num: 0, den: 1 };
    pub const ONE: Rational = Rational { num: 1, den: 1 };

    /// Reduced `num/den`, sign normalized to a positive denominator;
    /// `None` when `den` is zero.
    pub fn new(num: i128, den: i128) -> Option<Self> {
        if den == 0 {
            return None;
        }
        let (num, den) = if den < 0 { (-num, -den) } else { (num, den) };
        let g = gcd(num.unsigned_abs(), den.unsigned_abs());
        Some(Rational {
            num: num / g as i128,
            den: den / g as i128,
        })
    }

    /// Parses the exact rational a plain decimal string denotes
    /// ("0.9", "1", "0.875" — digits and an optional point, no exponent).
    /// `None` on malformed input or i128 overflow.
    pub fn from_decimal(text: &str) -> Option<Self> {
        let text = text.trim();
        let (sign, rest) = match text.strip_prefix('-') {
            Some(r) => (-1i128, r),
            None => (1, text.strip_prefix('+').unwrap_or(text)),
        };
        let (int_part, frac_part) = match rest.split_once('.') {
            Some((i, f)) => (i, f),
            None => (rest, ""),
        };
        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }
        if !int_part.chars().all(|c| c.is_ascii_digit())
            || !frac_part.chars().all(|c| c.is_ascii_digit())
        {
            return None;
        }
        let mut num: i128 = 0;
        for c in int_part.chars().chain(frac_part.chars()) {
            num = num.checked_mul(10)?.checked_add((c as u8 - b'0') as i128)?;
        }
        let den = 10i128.checked_pow(frac_part.len() as u32)?;
        Rational::new(sign * num, den)
    }

    /// The declared probability as an exact rational: the shortest
    /// round-tripping decimal of the parsed f64 is the decimal the net
    /// declared (Rust's f64 `Display` never uses exponent notation).
    pub(super) fn declared_p(p: f64) -> Self {
        Rational::from_decimal(&format!("{p}")).expect("declared p renders as a plain decimal")
    }

    /// Exact terminating decimal (`None` when the denominator has prime
    /// factors other than 2 and 5 — [`Display`] is the contract then).
    pub fn to_decimal_string(&self) -> Option<String> {
        let (twos, fives, rest) = split_denominator(self.den);
        if rest != 1 {
            return None;
        }
        let decimals = twos.max(fives);
        let sign = if self.num < 0 { "-" } else { "" };
        let den_u = self.den as u128;
        let int_part = self.num.unsigned_abs() / den_u;
        if decimals == 0 {
            return Some(format!("{sign}{int_part}"));
        }
        Some(format!("{sign}{int_part}.{}", self.frac_digits(decimals)?))
    }

    /// Nearest f64 — for the ±1e-6 oracle tolerance in tests and reports.
    pub fn approx_f64(&self) -> f64 {
        self.num as f64 / self.den as f64
    }

    /// Long-divides exactly `decimals` fraction digits for a terminating
    /// decimal; `None` on i128-scale overflow while emitting.
    fn frac_digits(&self, decimals: u32) -> Option<String> {
        let den_u = self.den as u128;
        let mut rem = self.num.unsigned_abs() % den_u;
        let mut frac = String::new();
        for _ in 0..decimals {
            rem = rem.checked_mul(10)?;
            frac.push((b'0' + (rem / den_u) as u8) as char);
            rem %= den_u;
        }
        Some(frac)
    }

    // Inherent names kept (not std::ops impls): call sites use the explicit
    // checked-Option semantics; clippy's should_implement_trait is silent by
    // design here.
    #[allow(clippy::should_implement_trait)]
    pub fn add(self, o: Self) -> Option<Self> {
        Rational::new(
            self.num
                .checked_mul(o.den)?
                .checked_add(o.num.checked_mul(self.den)?)?,
            self.den.checked_mul(o.den)?,
        )
    }

    #[allow(clippy::should_implement_trait)]
    pub fn sub(self, o: Self) -> Option<Self> {
        Rational::new(
            self.num
                .checked_mul(o.den)?
                .checked_sub(o.num.checked_mul(self.den)?)?,
            self.den.checked_mul(o.den)?,
        )
    }

    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, o: Self) -> Option<Self> {
        Rational::new(self.num.checked_mul(o.num)?, self.den.checked_mul(o.den)?)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn div(self, o: Self) -> Option<Self> {
        self.mul(o.inv()?)
    }

    /// Multiplicative inverse; `None` for zero.
    pub fn inv(self) -> Option<Self> {
        Rational::new(self.den, self.num)
    }
}

impl std::fmt::Display for Rational {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

/// Splits `den` into its 2- and 5-factors and the rest; `rest != 1` means
/// the decimal does not terminate.
fn split_denominator(mut den: i128) -> (u32, u32, i128) {
    let mut twos = 0u32;
    while den % 2 == 0 {
        den /= 2;
        twos += 1;
    }
    let mut fives = 0u32;
    while den % 5 == 0 {
        den /= 5;
        fives += 1;
    }
    (twos, fives, den)
}
