use crate::*;

pub const BIGINT_MAX_BITS: u64 = 8 * 100_000_000;

#[derive(Clone, Eq)]
pub struct BigInt
{
    bigint: num_bigint::BigInt,
    pub size: Option<usize>,
}

impl BigInt
{
    pub fn new<T>(
        value: T,
        size: Option<usize>)
        -> BigInt
        where T: Into<num_bigint::BigInt>
    { panic!("STUB: not implemented") }

    pub fn as_string(&self) -> String
    { panic!("STUB: not implemented") }

    pub fn to_str_radix(&self, radix: usize) -> String
    { panic!("STUB: not implemented") }

    pub fn from_bytes_be(bytes: &[u8]) -> BigInt
    { panic!("STUB: not implemented") }

    pub fn set_bit(&mut self, index: usize, value: bool)
    { panic!("STUB: not implemented") }

    pub fn get_bit(&self, index: usize) -> bool
    { panic!("STUB: not implemented") }

    pub fn min_size(&self) -> usize
    { panic!("STUB: not implemented") }

    pub fn size_or_min_size(&self) -> usize
    { panic!("STUB: not implemented") }

    pub fn sign(&self) -> isize
    { panic!("STUB: not implemented") }

    pub fn maybe_into<T>(&self) -> Option<T>
        where T: for<'a> TryFrom<&'a num_bigint::BigInt>
    { panic!("STUB: not implemented") }

    pub fn checked_into<T>(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span)
        -> Result<T, ()>
        where T: for<'a> TryFrom<&'a num_bigint::BigInt>
    { panic!("STUB: not implemented") }

    pub fn checked_into_nonzero_usize(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span)
        -> Result<usize, ()>
    { panic!("STUB: not implemented") }

    pub fn checked_add(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        rhs: &BigInt)
        -> Result<BigInt, ()>
    { panic!("STUB: not implemented") }

    pub fn maybe_sub(
        &self,
        rhs: &BigInt)
        -> Option<BigInt>
    { panic!("STUB: not implemented") }

    pub fn checked_sub(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        rhs: &BigInt)
        -> Result<BigInt, ()>
    { panic!("STUB: not implemented") }

    pub fn maybe_mul(
        &self,
        rhs: &BigInt)
        -> Option<BigInt>
    { panic!("STUB: not implemented") }

    pub fn checked_mul(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        rhs: &BigInt)
        -> Result<BigInt, ()>
    { panic!("STUB: not implemented") }

    pub fn checked_div(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        rhs: &BigInt)
        -> Result<BigInt, ()>
    { panic!("STUB: not implemented") }

    pub fn checked_mod(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        rhs: &BigInt)
        -> Result<BigInt, ()>
    { panic!("STUB: not implemented") }

    pub fn checked_shl(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        rhs: &BigInt)
        -> Result<BigInt, ()>
    { panic!("STUB: not implemented") }
    
    pub fn checked_shr(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        rhs: &BigInt)
        -> Result<BigInt, ()>
    { panic!("STUB: not implemented") }
    
    pub fn slice(
        &self,
        left: usize,
        right: usize)
        -> BigInt
    { panic!("STUB: not implemented") }
    
    pub fn checked_slice(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        left: usize,
        right: usize)
        -> Result<BigInt, ()>
    { panic!("STUB: not implemented") }
    
    pub fn concat(
        &self,
        lhs_slice: (usize, usize),
        rhs: &BigInt,
        rhs_slice: (usize, usize))
        -> BigInt
    { panic!("STUB: not implemented") }

    pub fn convert_le(&self) -> BigInt
    { panic!("STUB: not implemented") }
}

impl std::fmt::Debug for BigInt
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    { panic!("STUB: not implemented") }
}

impl<T: Into<num_bigint::BigInt>> From<T> for BigInt
{
    fn from(value: T) -> BigInt
    { panic!("STUB: not implemented") }
}

impl std::ops::Not for &BigInt
{
    type Output = BigInt;

    fn not(self) -> Self::Output
    { panic!("STUB: not implemented") }
}

impl std::ops::Neg for &BigInt
{
    type Output = BigInt;

    fn neg(self) -> Self::Output
    { panic!("STUB: not implemented") }
}

impl std::ops::BitAnd for &BigInt
{
    type Output = BigInt;

    fn bitand(self, rhs: &BigInt) -> Self::Output
    { panic!("STUB: not implemented") }
}

impl std::ops::BitOr for &BigInt
{
    type Output = BigInt;

    fn bitor(self, rhs: &BigInt) -> Self::Output
    { panic!("STUB: not implemented") }
}

impl std::ops::BitXor for &BigInt
{
    type Output = BigInt;

    fn bitxor(self, rhs: &BigInt) -> Self::Output
    { panic!("STUB: not implemented") }
}

impl std::cmp::PartialEq for BigInt
{
    fn eq(&self, rhs: &BigInt) -> bool
    { panic!("STUB: not implemented") }
}

impl std::cmp::PartialOrd for BigInt
{
    fn partial_cmp(&self, rhs: &BigInt) -> Option<std::cmp::Ordering>
    { panic!("STUB: not implemented") }
}

impl std::cmp::Ord for BigInt
{
    fn cmp(&self, rhs: &BigInt) -> std::cmp::Ordering
    { panic!("STUB: not implemented") }
}

impl std::fmt::LowerHex for BigInt
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error>
    { panic!("STUB: not implemented") }
}