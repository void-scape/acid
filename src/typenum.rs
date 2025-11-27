pub trait Unsigned: Default {
    const USIZE: usize;
}

#[derive(Default)]
pub struct UTerm;
impl Unsigned for UTerm {
    const USIZE: usize = 0;
}

#[derive(Default)]
pub struct U<L, B> {
    lhs: L,
    _bit: B,
}
impl<L: Unsigned, B: Unsigned> Unsigned for U<L, B> {
    const USIZE: usize = B::USIZE | L::USIZE << 1;
}

#[derive(Default)]
pub struct B0;
impl Unsigned for B0 {
    const USIZE: usize = 0;
}

#[derive(Default)]
pub struct B1;
impl Unsigned for B1 {
    const USIZE: usize = 1;
}

// ADDING

use core::ops::Add;
pub type Sum<L, R> = <L as Add<R>>::Output;

impl Add for UTerm {
    type Output = UTerm;
    #[inline]
    fn add(self, _: UTerm) -> Self::Output {
        UTerm
    }
}

impl Add<B0> for UTerm {
    type Output = UTerm;
    #[inline]
    fn add(self, _: B0) -> Self::Output {
        UTerm
    }
}

impl Add<B1> for UTerm {
    type Output = U<UTerm, B1>;
    #[inline]
    fn add(self, _: B1) -> Self::Output {
        U::default()
    }
}

impl<L: Unsigned> Add<B1> for U<L, B0> {
    type Output = U<L, B1>;
    #[inline]
    fn add(self, _: B1) -> Self::Output {
        U::default()
    }
}

impl<L: Unsigned> Add<B1> for U<L, B1>
where
    L: Add<B1>,
    Sum<L, B1>: Unsigned,
{
    type Output = U<Sum<L, B1>, B1>;
    #[inline]
    fn add(self, _: B1) -> Self::Output {
        U::default()
    }
}

impl<L: Unsigned, B: Unsigned> Add<U<L, B>> for UTerm {
    type Output = U<L, B>;
    #[inline]
    fn add(self, _: U<L, B>) -> Self::Output {
        U::default()
    }
}

impl<L: Unsigned, B: Unsigned> Add<UTerm> for U<L, B> {
    type Output = U<L, B>;
    #[inline]
    fn add(self, _: UTerm) -> Self::Output {
        U::default()
    }
}

impl<L1: Unsigned, L2: Unsigned> Add<U<L1, B0>> for U<L2, B0>
where
    L1: Add<L2>,
    Sum<L1, L2>: Unsigned,
{
    type Output = U<Sum<L1, L2>, B0>;
    #[inline]
    fn add(self, _: U<L1, B0>) -> Self::Output {
        U::default()
    }
}

impl<L1: Unsigned, L2: Unsigned> Add<U<L1, B1>> for U<L2, B0>
where
    L1: Add<L2>,
    Sum<L1, L2>: Unsigned,
{
    type Output = U<Sum<L1, L2>, B1>;
    #[inline]
    fn add(self, _: U<L1, B1>) -> Self::Output {
        U::default()
    }
}

impl<L1: Unsigned, L2: Unsigned> Add<U<L1, B0>> for U<L2, B1>
where
    L1: Add<L2>,
    Sum<L1, L2>: Unsigned,
{
    type Output = U<Sum<L1, L2>, B1>;
    #[inline]
    fn add(self, _: U<L1, B0>) -> Self::Output {
        U::default()
    }
}

impl<L1: Unsigned, L2: Unsigned> Add<U<L1, B1>> for U<L2, B1>
where
    L1: Add<L2>,
    Sum<L1, L2>: Add<B1>,
    Sum<Sum<L1, L2>, B1>: Unsigned,
{
    type Output = U<Sum<Sum<L1, L2>, B1>, B0>;
    #[inline]
    fn add(self, _: U<L1, B1>) -> Self::Output {
        U::default()
    }
}

// SUBING

use core::ops::Sub;
pub type Diff<L, R> = <L as Sub<R>>::Output;
pub type PrivateSubOut<L, R> = <L as PrivateSub<R>>::Output;
pub trait PrivateSub<Rhs> {
    type Output;
    fn private_sub(self, rhs: Rhs) -> Self::Output;
}

impl Sub<B0> for UTerm {
    type Output = UTerm;
    #[inline]
    fn sub(self, _: B0) -> Self::Output {
        UTerm
    }
}

impl<L: Unsigned, B: Unsigned> Sub<B0> for U<L, B> {
    type Output = U<L, B>;
    #[inline]
    fn sub(self, _: B0) -> Self::Output {
        U::default()
    }
}

impl<L: Unsigned, B: Unsigned> Sub<B1> for U<U<L, B>, B1> {
    type Output = U<U<L, B>, B0>;
    #[inline]
    fn sub(self, _: B1) -> Self::Output {
        U::default()
    }
}

impl Sub<B1> for U<UTerm, B1> {
    type Output = UTerm;
    #[inline]
    fn sub(self, _: B1) -> Self::Output {
        UTerm
    }
}

impl<L: Unsigned> Sub<B1> for U<L, B0>
where
    L: Sub<B1>,
    Diff<L, B1>: Unsigned,
{
    type Output = U<Diff<L, B1>, B1>;
    #[inline]
    fn sub(self, _: B1) -> Self::Output {
        U::default()
    }
}

impl Sub for UTerm {
    type Output = UTerm;
    #[inline]
    fn sub(self, _: UTerm) -> Self::Output {
        UTerm
    }
}

impl<L1: Unsigned, B: Unsigned, L2: Unsigned> Sub<L2> for U<L1, B>
where
    U<L1, B>: PrivateSub<L2>,
{
    type Output = PrivateSubOut<U<L1, B>, L2>;
    #[inline]
    fn sub(self, rhs: L2) -> Self::Output {
        self.private_sub(rhs)
    }
}

impl<U: Unsigned> PrivateSub<UTerm> for U {
    type Output = U;
    #[inline]
    fn private_sub(self, _: UTerm) -> Self::Output {
        self
    }
}

impl<L1: Unsigned, L2: Unsigned> PrivateSub<U<L2, B0>> for U<L1, B0>
where
    L1: PrivateSub<L2>,
    U<PrivateSubOut<L1, L2>, B0>: Unsigned,
{
    type Output = U<PrivateSubOut<L1, L2>, B0>;
    #[inline]
    fn private_sub(self, _: U<L2, B0>) -> Self::Output {
        U::default()
    }
}

impl<L1: Unsigned, L2: Unsigned> PrivateSub<U<L2, B1>> for U<L1, B0>
where
    L1: PrivateSub<L2>,
    PrivateSubOut<L1, L2>: Sub<B1>,
    U<Diff<PrivateSubOut<L1, L2>, B1>, B1>: Unsigned,
{
    type Output = U<Diff<PrivateSubOut<L1, L2>, B1>, B1>;
    #[inline]
    fn private_sub(self, _: U<L2, B1>) -> Self::Output {
        U::default()
    }
}

impl<L1: Unsigned, L2: Unsigned> PrivateSub<U<L2, B0>> for U<L1, B1>
where
    L1: PrivateSub<L2>,
    U<PrivateSubOut<L1, L2>, B1>: Unsigned,
{
    type Output = U<PrivateSubOut<L1, L2>, B1>;
    #[inline]
    fn private_sub(self, _: U<L2, B0>) -> Self::Output {
        U::default()
    }
}

impl<L1: Unsigned, L2: Unsigned> PrivateSub<U<L2, B1>> for U<L1, B1>
where
    L1: PrivateSub<L2>,
    U<PrivateSubOut<L1, L2>, B0>: Unsigned,
{
    type Output = U<PrivateSubOut<L1, L2>, B0>;
    #[inline]
    fn private_sub(self, _: U<L2, B1>) -> Self::Output {
        U::default()
    }
}

pub type U0 = UTerm;
pub type U1 = U<UTerm, B1>;
pub type U2 = U<U<UTerm, B1>, B0>;
pub type U3 = U<U<UTerm, B1>, B1>;
pub type U4 = U<U<U<UTerm, B1>, B0>, B0>;
pub type U5 = U<U<U<UTerm, B1>, B0>, B1>;
pub type U6 = U<U<U<UTerm, B1>, B1>, B0>;
pub type U7 = U<U<U<UTerm, B1>, B1>, B1>;
pub type U8 = U<U<U<U<UTerm, B1>, B0>, B0>, B0>;
pub type U9 = U<U<U<U<UTerm, B1>, B0>, B0>, B1>;
pub type U10 = U<U<U<U<UTerm, B1>, B0>, B1>, B0>;
pub type U11 = U<U<U<U<UTerm, B1>, B0>, B1>, B1>;
pub type U12 = U<U<U<U<UTerm, B1>, B1>, B0>, B0>;
pub type U13 = U<U<U<U<UTerm, B1>, B1>, B0>, B1>;
pub type U14 = U<U<U<U<UTerm, B1>, B1>, B1>, B0>;
pub type U15 = U<U<U<U<UTerm, B1>, B1>, B1>, B1>;
pub type U16 = U<U<U<U<U<UTerm, B1>, B0>, B0>, B0>, B0>;

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn unsigned() {
        assert_eq!(U0::USIZE, 0);
        assert_eq!(U1::USIZE, 1);
        assert_eq!(U2::USIZE, 2);
        assert_eq!(U3::USIZE, 3);
    }

    #[test]
    fn add() {
        assert_eq!(Sum::<U0, U0>::USIZE, 0);
        assert_eq!(Sum::<U1, U0>::USIZE, 1);
        assert_eq!(Sum::<U0, U1>::USIZE, 1);
        assert_eq!(Sum::<U2, U0>::USIZE, 2);
        assert_eq!(Sum::<U0, U2>::USIZE, 2);
        assert_eq!(Sum::<U3, U0>::USIZE, 3);
        assert_eq!(Sum::<U0, U3>::USIZE, 3);

        assert_eq!(Sum::<U1, U1>::USIZE, 2);
        assert_eq!(Sum::<U2, U1>::USIZE, 3);
        assert_eq!(Sum::<U1, U2>::USIZE, 3);
        assert_eq!(Sum::<U3, U2>::USIZE, 5);
        assert_eq!(Sum::<U3, U3>::USIZE, 6);
    }

    #[test]
    fn sub() {
        assert_eq!(Diff::<U0, U0>::USIZE, 0);
        assert_eq!(Diff::<U1, U0>::USIZE, 1);
        assert_eq!(Diff::<U2, U0>::USIZE, 2);
        assert_eq!(Diff::<U3, U0>::USIZE, 3);

        assert_eq!(Diff::<U1, U1>::USIZE, 0);
        assert_eq!(Diff::<U13, U7>::USIZE, 6);
        assert_eq!(Diff::<U3, U2>::USIZE, 1);
        assert_eq!(Diff::<U3, U3>::USIZE, 0);
        assert_eq!(Diff::<U8, U1>::USIZE, 7);
    }
}
