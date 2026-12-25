//! Plain RSA for the login block, which is all the protocol uses it for.
//!
//! This is as weak as it was in 2004: the key is 512 bits and nothing is padded. Never use it for real secrets.

use std::cmp::Ordering;

/// Little-endian 32-bit digits without leading zeros.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Number(Vec<u32>);

impl Number {
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self::trimmed(bytes.rchunks(4).map(|chunk| {
            chunk.iter().fold(0, |digit, &byte| digit << 8 | u32::from(byte))
        }).collect())
    }

    pub fn from_decimal(text: &str) -> Option<Self> {
        let mut digits: Vec<u32> = Vec::new();
        for c in text.chars() {
            let mut carry = u64::from(c.to_digit(10)?);
            for digit in &mut digits {
                carry += u64::from(*digit) * 10;
                *digit = carry as u32;
                carry >>= 32;
            }
            if carry != 0 {
                digits.push(carry as u32);
            }
        }
        (!text.is_empty()).then(|| Self::trimmed(digits))
    }

    pub fn to_decimal(&self) -> String {
        let mut rest = self.clone();
        let mut text = Vec::new();
        while !rest.0.is_empty() {
            let digit;
            (rest, digit) = rest.divide(10);
            text.push(b'0' + digit as u8);
        }
        if text.is_empty() {
            text.push(b'0');
        }
        text.iter().rev().map(|&digit| char::from(digit)).collect()
    }

    /// The quotient and the rest.
    fn divide(&self, by: u32) -> (Self, u32) {
        let mut rest = 0;
        let mut digits = self.0.clone();
        for digit in digits.iter_mut().rev() {
            let all = rest << 32 | u64::from(*digit);
            *digit = (all / u64::from(by)) as u32;
            rest = all % u64::from(by);
        }
        (Self::trimmed(digits), rest as u32)
    }

    /// `self * other + more`
    fn times(&self, other: &Self, more: u32) -> Self {
        let mut digits = vec![0; self.0.len() + other.0.len() + 1];
        digits[0] = more;
        for (i, a) in self.0.iter().enumerate() {
            let mut carry = 0;
            for (j, digit) in digits[i..].iter_mut().enumerate() {
                carry += u64::from(*digit) + u64::from(*a) * u64::from(other.0.get(j).copied().unwrap_or(0));
                *digit = carry as u32;
                carry >>= 32;
            }
        }
        Self::trimmed(digits)
    }

    /// `self ^ exponent % modulus`, for a number already below the modulus.
    fn power(&self, exponent: &Self, modulus: &Self) -> Self {
        (0..exponent.bits()).rev().fold(Number(vec![1]), |total, bit| {
            let squared = total.multiply(&total, modulus);
            if exponent.bit(bit) { squared.multiply(self, modulus) } else { squared }
        })
    }

    /// The one before an odd number.
    fn before(&self) -> Self {
        let mut digits = self.0.clone();
        digits[0] &= !1;
        Self::trimmed(digits)
    }

    /// Miller and Rabin's test, for an odd number. Wrong about one in 2^40 at most, and far fewer of those picked at random.
    fn is_prime(&self, random: &mut impl FnMut() -> u32) -> bool {
        if (3..2000).step_by(2).any(|small| self.divide(small).1 == 0) {
            return false;
        }
        let (one, minus_one) = (Number(vec![1]), self.before());
        let twos = (0..).find(|&bit| minus_one.bit(bit)).unwrap_or(0);
        let odd = (0..twos).fold(minus_one.clone(), |n, _| n.divide(2).0);
        (0..20).all(|_| {
            let mut x = Number(vec![random() | 2]).power(&odd, self);
            x == one || (0..twos).any(|_| {
                let found = x == minus_one;
                x = x.multiply(&x, self);
                found
            })
        })
    }

    fn trimmed(mut digits: Vec<u32>) -> Self {
        while digits.last() == Some(&0) {
            digits.pop();
        }
        Self(digits)
    }

    /// Big-endian without leading zeros.
    pub fn to_bytes(&self) -> Vec<u8> {
        let bytes = self.0.iter().rev().flat_map(|digit| digit.to_be_bytes());
        bytes.skip_while(|&byte| byte == 0).collect()
    }

    fn bit(&self, at: usize) -> bool {
        self.0.get(at / 32).is_some_and(|digit| digit >> (at % 32) & 1 != 0)
    }

    fn bits(&self) -> usize {
        self.0.len() * 32
    }

    fn compare(&self, other: &Self) -> Ordering {
        self.0.len().cmp(&other.0.len()).then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }

    /// `(self + other) % modulus`, for numbers already below the modulus.
    fn add(&self, other: &Self, modulus: &Self) -> Self {
        let mut digits = Vec::with_capacity(modulus.0.len() + 1);
        let mut carry = 0;
        for i in 0..self.0.len().max(other.0.len()) {
            let digit = |number: &Self| u64::from(number.0.get(i).copied().unwrap_or(0));
            carry += digit(self) + digit(other);
            digits.push(carry as u32);
            carry >>= 32;
        }
        digits.push(carry as u32);
        let mut sum = Self::trimmed(digits);
        if sum.compare(modulus) != Ordering::Less {
            let mut borrow = 0;
            for (i, digit) in sum.0.iter_mut().enumerate() {
                let difference = i64::from(*digit) - i64::from(modulus.0.get(i).copied().unwrap_or(0)) - borrow;
                *digit = difference as u32;
                borrow = i64::from(difference < 0);
            }
            sum = Self::trimmed(sum.0);
        }
        sum
    }

    fn multiply(&self, other: &Self, modulus: &Self) -> Self {
        (0..other.bits()).rev().fold(Self(Vec::new()), |total, bit| {
            let doubled = total.add(&total, modulus);
            if other.bit(bit) { doubled.add(self, modulus) } else { doubled }
        })
    }
}

/// Either half of a key pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    pub exponent: Number,
    pub modulus: Number,
}

impl Key {
    /// Encrypts with a public key or decrypts with a private one. Nothing if `data` is too long for the key.
    pub fn apply(&self, data: &[u8]) -> Option<Vec<u8>> {
        let base = Number::from_bytes(data);
        if base.compare(&self.modulus) != Ordering::Less {
            return None;
        }
        Some(base.power(&self.exponent, &self.modulus).to_bytes())
    }

    /// A new public key of 512 bits and its private one. Nobody must be able to guess what `random` gives.
    pub fn pair(mut random: impl FnMut() -> u32) -> (Key, Key) {
        const EXPONENT: u32 = 65537;
        let mut prime = || loop {
            // With the top two bits set the product has all of its 512.
            let mut digits: Vec<u32> = (0..8).map(|_| random()).collect();
            digits[0] |= 1;
            digits[7] |= 3 << 30;
            let number = Number(digits);
            if number.divide(EXPONENT).1 != 1 && number.is_prime(&mut random) {
                return number;
            }
        };
        let (p, q) = (prime(), prime());
        let modulus = p.times(&q, 0);
        let around = p.before().times(&q.before(), 0);
        // The private exponent is (times * around + 1) / EXPONENT, for the `times` that leaves no rest.
        let (e, rest) = (u64::from(EXPONENT), u64::from(around.divide(EXPONENT).1));
        let inverse = (0..e - 2).fold(1, |total, _| total * rest % e);
        let private = around.times(&Number(vec![(e - inverse) as u32]), 1).divide(EXPONENT).0;
        (Key { exponent: Number(vec![EXPONENT]), modulus: modulus.clone() }, Key { exponent: private, modulus })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_undo_each_other() {
        let mut state = 7u64;
        let mut random = || {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (state >> 32) as u32
        };
        for _ in 0..3 {
            let (public, private) = Key::pair(&mut random);
            assert_eq!(public.modulus.to_bytes().len(), 64);
            let data: Vec<u8> = (1..=60).collect();
            let sealed = public.apply(&data).unwrap();
            assert_ne!(sealed, data);
            assert_eq!(private.apply(&sealed).unwrap(), data);
        }
    }

    #[test]
    fn primes_are_found() {
        let decimal = |text| Number::from_decimal(text).unwrap();
        let mut random = || 123_456_789;
        // 2^89 - 1 and 2^107 - 1 are prime, 2^83 - 1 and 2^101 - 1 are not.
        for (number, prime) in [("618970019642690137449562111", true), ("162259276829213363391578010288127", true),
            ("9671406556917033397649407", false), ("2535301200456458802993406410751", false)] {
            assert_eq!(decimal(number).is_prime(&mut random), prime, "{number}");
            assert_eq!(decimal(number).to_decimal(), number);
        }
    }
}
