use crate::{Config, F, Process};

#[derive(Clone, Copy)]
pub struct An<T: Process>(pub T);

impl<T: Process> core::ops::Deref for An<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: Process> core::ops::DerefMut for An<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T> Process for An<T>
where
    T: Process,
{
    const IN: usize = T::IN;
    const OUT: usize = T::OUT;

    fn reset(&mut self) {
        self.0.reset();
    }
    fn sample(&mut self, config: &crate::Config, input: F<{ Self::IN }>) -> F<Self::OUT> {
        self.0.sample(config, input)
    }
}

// pub struct C<const N: usize>(F<N>);
// pub fn c(c: f32) -> An<C<1>> {
//     An(C(F([c])))
// }
//
// impl<const N: usize> Process for C<N> {
//     type Input = ();
//     type Output = F<N>;
//     fn sample(&mut self, _: &Config, _: Self::Input) -> Self::Output {
//         self.0
//     }
// }
//
// macro_rules! impl_ops {
//     ($an:ident, $op:ident) => {
//         pub struct $an<X, Y> {
//             x: X,
//             y: Y,
//         }
//
//         impl<X, Y> core::ops::$an<Y> for An<X>
//         where
//             $an<X, Y>: Process,
//         {
//             type Output = An<$an<X, Y>>;
//             fn $op(self, rhs: Y) -> Self::Output {
//                 An($an { x: self.0, y: rhs })
//             }
//         }
//
//         impl<const INX: usize, const INY: usize, X, Y> Process for $an<X, Y>
//         where
//             X: Process<Input = F<INX>, Output = Y::Output>,
//             Y: Process<Input = F<INY>>,
//             Y::Output: core::ops::$an<Y::Output>,
//             <X::Output as core::ops::$an<X::Output>>::Output: Frame,
//         {
//             type Input = Y::Input;
//             type Output = <X::Output as core::ops::$an<X::Output>>::Output;
//             fn sample(&mut self, config: &Config, _: Self::Input) -> Self::Output {
//                 use core::ops::$an;
//                 let x = self.x.sample(config, ());
//                 let y = self.y.sample(config, ());
//                 x.$op(y)
//             }
//         }
//     };
// }
//
// impl_ops!(Add, add);
// impl_ops!(Sub, sub);
// impl_ops!(Mul, mul);
// impl_ops!(Div, div);
//
// pub struct Pipe<X, Y> {
//     x: X,
//     y: Y,
// }
//
// impl<X, Y> core::ops::Shr<Y> for An<X>
// where
//     X: Process<Output = Y::Input>,
//     Y: Process,
// {
//     type Output = An<Pipe<X, Y>>;
//     fn shr(self, rhs: Y) -> Self::Output {
//         An(Pipe { x: self.0, y: rhs })
//     }
// }
//
// impl<X, Y> Process for Pipe<X, Y>
// where
//     X: Process<Output = Y::Input>,
//     Y: Process,
// {
//     type Input = X::Input;
//     type Output = Y::Output;
//
//     fn sample(&mut self, config: &Config, input: Self::Input) -> Self::Output {
//         let yinput = self.x.sample(config, input);
//         self.y.sample(config, yinput)
//     }
// }
//
// pub struct Stack<X, Y> {
//     x: X,
//     y: Y,
// }
//
// impl<const XS: usize, const YX: usize, X, Y> core::ops::BitOr<Y> for An<X>
// where
//     X: Process<Input = Y::Input, Output = F<XS>>,
//     Y: Process<Output = F<YX>>,
//     [(); XS + YX]:,
// {
//     type Output = An<Stack<X, Y>>;
//     fn bitor(self, rhs: Y) -> Self::Output {
//         An(Stack { x: self.0, y: rhs })
//     }
// }
//
// impl<const XS: usize, const YX: usize, X, Y> Process for Stack<X, Y>
// where
//     X: Process<Input = Y::Input, Output = F<XS>>,
//     Y: Process<Output = F<YX>>,
//     [(); XS + YX]:,
// {
//     type Input = X::Input;
//     type Output = F<{ XS + YX }>;
//
//     fn sample(&mut self, config: &Config, input: Self::Input) -> Self::Output {
//         let x_out = self.x.sample(config, input);
//         let y_out = self.y.sample(config, input);
//         let mut out = F([0.0; XS + YX]);
//         out[..XS].copy_from_slice(x_out.as_slice());
//         out[XS..].copy_from_slice(y_out.as_slice());
//         out
//     }
// }
