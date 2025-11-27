#![allow(incomplete_features)]
#![feature(generic_const_exprs)]

use crate::typenum::Unsigned;
use std::marker::PhantomData;

pub mod typenum;
// // pub mod filter;
// // pub mod math;
// // pub mod note;
// pub mod ops;
// // pub mod osc;
// // pub mod rng;
//
// pub mod prelude {
//     // pub use super::filter::*;
//     // pub use super::note::*;
//     // // pub use super::ops::*;
//     // pub use super::osc::*;
//     // pub use super::rng::*;
//     // pub use super::{Process, ResetExt, env, expdecay, fmono, samples};
// }
//
// use crate::math::IntoSignal;
// use prelude::*;
// use std::marker::PhantomData;
//
// crate::acid!(
//     bpm: 140.0,
//     kick: kick909(),
//     bass: bass() * 0.1,
// );
//
// #[allow(clippy::precedence)]
// fn kick909() -> An<impl MonoSrcBound> {
//     use prelude::*;
//
//     let beat = seq((1, 0, 0, 0)).seg(4);
//     let pressure = env(|_, t| fmono(((-t * 16.0).exp()) as f32)).res(beat) * 125;
//     (pressure + 50 >> sin() >> fadein(0.005).res(beat))
//         * env(|_, t| fmono((-t * 12.0).exp() as f32)).res(beat)
// }
//
// #[allow(clippy::precedence)]
// fn bass() -> An<impl MonoSrcBound> {
//     use prelude::*;
//
//     let notes = rand(28).res(samples(16)).seg(4) >> dphrydom();
//     notes / 2 * seq((1, 2, 1, 2, 2)).seg(1)
//         >> saw()
//         >> lpf(sin_hz(0.5) * 50 + 400)
//             .q(12)
//             .depth(2)
//             .env(expdecay(0.1).res(samples(16)).seg(4))
// }
//
// #[macro_export]
// macro_rules! mix {
//     ($output:expr, $($samples:expr),+) => {
//         let output_len = $output.len();
//         $(debug_assert!($samples.len() >= output_len);)*
//         for i in 0..output_len {
//             let mut sum = 0f32;
//             $(sum += $samples[i];)+
//             $output[i] = sum;
//         }
//     }
// }
// #[macro_export]
// macro_rules! acid {
//     {
//         bpm: $bpm:expr,
//         $($name:ident: $sound:expr),* $(,)?
//     } => {
//         // need to send to the audio thread in `glazer::audio_stub`
//         unsafe impl Send for Acid {}
//         pub struct Acid {
//             limiters: Vec<$crate::prelude::Limiter>,
//             sounds: Vec<(Box<dyn $crate::Process<0, 1>>, Vec<f32>)>,
//         }
//         impl Default for Acid {
//             fn default() -> Self {
//                 Self {
//                     limiters: Vec::new(),
//                     sounds: build_sounds(),
//                 }
//             }
//         }
//         impl Acid {
//             pub fn rebuild_sounds(&mut self) {
//                 self.sounds = build_sounds();
//             }
//             pub fn process(&mut self, samples: &mut [f32], sample_rate: u32, channels: usize) {
//                 let [$($name),*] = &mut self.sounds[..] else { unreachable!() };
//                 let len = samples.len();
//                 $(if $name.1.len() < len { $name.1.extend((0..len).map(|_| 0.0)) })*
//                 let config = $crate::Config {
//                     sample_rate: sample_rate as f64,
//                     sample_duration: 1.0 / sample_rate as f64,
//                     channels,
//                     bpm: $bpm,
//                     spb: (60.0 / ($bpm)) * sample_rate as f64,
//                     bps: 1.0 / ((60.0 / ($bpm)) * sample_rate as f64),
//                 };
//                 $(
//                     let buf = &mut $name.1[0..len];
//                     for frame in buf.chunks_mut(channels) {
//                         let sample = $name.0.sample(&config, Default::default());
//                         frame.fill(sample.0[0]);
//                     }
//                 )*
//                 while self.limiters.len() < channels {
//                     self.limiters.push(
//                         $crate::prelude::Limiter::new(
//                             $crate::ms(1.0),
//                             $crate::ms(500.0),
//                             sample_rate as f64,
//                         )
//                     );
//                 }
//                 $crate::mix!(samples, $($name.1),*);
//                 for frame in samples.chunks_mut(channels) {
//                     for (sample, limiter) in frame.iter_mut().zip(self.limiters.iter_mut()) {
//                         *sample = $crate::math::clamp(limiter.limit(*sample));
//                     }
//                 }
//             }
//         }
//         fn build_sounds() -> Vec<(Box<dyn $crate::Process<0, 1>>, Vec<f32>)> {
//             vec![$((Box::new($sound), Vec::new())),*]
//         }
//     };
// }
//
// pub fn ms(ms: f32) -> f32 {
//     ms / 1_000.0
// }
//
// pub fn fmono(s: f32) -> F<1> {
//     F([s])
// }
#[derive(Clone, Copy)]
pub struct F<C: Unsigned>([f32; C::USIZE])
// impl<const CH: usize> Default for F<CH> {
//     fn default() -> Self {
//         Self([0.0; CH])
//     }
// }
// macro_rules! impl_fops {
//     ($trait:ident, $op:ident) => {
//         impl<const CH: usize> core::ops::$trait for F<CH> {
//             type Output = Self;
//             fn $op(mut self, rhs: Self) -> Self::Output {
//                 for i in 0..CH {
//                     self.0[i] = self.0[i].$op(rhs.0[i]);
//                 }
//                 self
//             }
//         }
//     };
// }
// impl_fops!(Add, add);
// impl_fops!(Sub, sub);
// impl_fops!(Mul, mul);
// impl_fops!(Div, div);
// impl<const CHANNELS: usize> core::ops::Deref for F<CHANNELS> {
//     type Target = [f32; CHANNELS];
//     fn deref(&self) -> &Self::Target {
//         &self.0
//     }
// }
// impl<const CHANNELS: usize> core::ops::DerefMut for F<CHANNELS> {
//     fn deref_mut(&mut self) -> &mut Self::Target {
//         &mut self.0
//     }
// }
pub trait Process {
    type Input: Unsigned;
    type Output: Unsigned;

    fn reset(&mut self) {}
    fn sample(&mut self, config: &Config, input: F<Self::Input>) -> F<Self::Output>;
    // fn filter_mono(&mut self, config: &Config) -> f32 {
    //     debug_assert_eq!(IN, 0);
    //     debug_assert_eq!(OUT, 1);
    //     self.sample(config, F([0.0; IN]))[0]
    // }
}

// impl<T> Process<0, 1> for T
// where
//     T: IntoSignal,
// {
//     fn sample(&mut self, _: &Config, _: F<0>) -> F<1> {
//         fmono(self.into_f32())
//     }
// }
//
pub struct Config {
    pub sample_rate: f64,
    pub sample_duration: f64,
    pub channels: usize,
    pub bpm: f64,
    pub spb: f64,
    pub bps: f64,
}
//
//
// pub fn src<Func, const CH: usize>(f: Func) -> An<SrcFunc<CH, Func>>
// where
//     SrcFunc<CH, Func>: Process<0, CH>,
// {
//     An(SrcFunc(f))
// }
//
// #[derive(Clone, Copy)]
// pub struct SrcFunc<const N: usize, Func>(Func);
// pub type MonoSrc<F> = SrcFunc<1, F>;
// pub type StereoSrc<F> = SrcFunc<2, F>;
//
// impl<const N: usize, Func> Process<0, N> for SrcFunc<N, Func>
// where
//     Func: FnMut(&Config) -> F<N>,
// {
//     fn sample(&mut self, config: &Config, _: F<0>) -> F<N> {
//         (self.0)(config)
//     }
// }
//
// pub fn process<const IN: usize, const OUT: usize, Func>(f: Func) -> An<ProcessFunc<IN, OUT, Func>>
// where
//     ProcessFunc<IN, OUT, Func>: Process<IN, OUT>,
//     Func: FnMut(&Config, F<IN>) -> F<OUT>,
// {
//     An(ProcessFunc(f))
// }
//
// #[derive(Clone, Copy)]
// pub struct ProcessFunc<const IN: usize, const OUT: usize, Func>(Func);
// pub type MonoProcess<Func> = ProcessFunc<1, 1, Func>;
// pub type StereoProcess<Func> = ProcessFunc<2, 2, Func>;
//
// impl<const IN: usize, const OUT: usize, Func> Process<IN, OUT> for ProcessFunc<IN, OUT, Func>
// where
//     Func: FnMut(&Config, F<IN>) -> F<OUT>,
// {
//     fn sample(&mut self, config: &Config, input: F<IN>) -> F<OUT> {
//         (self.0)(config, input)
//     }
// }
//
// pub fn env<const C: usize, Func>(f: Func) -> An<EnvFunc<{ C }, Func>>
// where
//     EnvFunc<{ C }, Func>: Process<0, { C }>,
//     Func: FnMut(&Config, f64) -> F<{ C }>,
// {
//     An(EnvFunc(f, 0.0))
// }
//
// #[derive(Clone, Copy)]
// pub struct EnvFunc<const N: usize, Func>(Func, f64);
// pub type MonoEnv<F> = EnvFunc<1, F>;
// pub type StereoEnv<F> = EnvFunc<2, F>;
//
// impl<const N: usize, Func> Process<0, N> for EnvFunc<N, Func>
// where
//     Func: FnMut(&Config, f64) -> F<N>,
// {
//     fn reset(&mut self) {
//         self.1 = 0.0;
//     }
//     fn sample(&mut self, config: &Config, _: F<0>) -> F<N> {
//         let sample = (self.0)(config, self.1);
//         self.1 += config.sample_duration;
//         sample
//     }
// }
//
// pub fn expdecay(duration: f64) -> An<MonoEnv<impl FnMut(&Config, f64) -> F<1>>> {
//     env(move |_, t| fmono((-5.0 * t / duration).exp() as f32))
// }
//
// pub fn pass<const CH: usize>(
//     channel: usize,
// ) -> An<ProcessFunc<CH, 1, impl FnMut(&Config, F<CH>) -> F<1>>> {
//     process(move |_, input: F<CH>| fmono(input[channel]))
// }
//
// crate::impl_wrapper_ext! {
//     pub trait ResetExt {
//         fn res<Trig>(self, trig: Trig) -> An<Reset<Self, Trig>>
//         where
//             Trig: MonoSrcBound
//         {
//             An(Reset {
//                 src:self,
//                 trig,
//                 triggered: false,
//             })
//         }
//     }
// }
//
// pub struct Reset<Src, Trig> {
//     src: Src,
//     trig: Trig,
//     triggered: bool,
// }
// impl<const IN: usize, const OUT: usize, Src, Trig> Process<IN, OUT> for Reset<Src, Trig>
// where
//     Src: Process<IN, OUT>,
//     Trig: Process<0, 1>,
// {
//     fn sample(&mut self, config: &Config, input: F<IN>) -> F<OUT> {
//         let trigger = self.trig.sample(config, ())[0];
//         if !self.triggered && trigger > 0.0 {
//             self.triggered = true;
//             self.src.reset();
//         } else if self.triggered && trigger <= 0.0 {
//             self.triggered = false;
//         }
//         self.src.sample(config, input)
//     }
// }
//
// pub fn samples(samples: usize) -> An<impl MonoSrcBound> {
//     count(samples).map(move |c| fmono((c[0] as usize == samples) as u32 as f32))
// }
//
// pub fn count(n: usize) -> An<MonoSrc<impl FnMut(&Config) -> F<1>>> {
//     let mut x = 0;
//     src(move |_: &Config| {
//         let xx = x;
//         x += 1;
//         if x > n {
//             x = 0;
//         }
//         fmono(xx as f32)
//     })
// }
//
// crate::impl_wrapper_ext! {
//     pub trait CombExt {
//         #[allow(clippy::type_complexity)]
//         fn map<Func>(mut self, mut f: Func) ->
//             An<ProcessFunc<IN, OUT, impl FnMut(&Config, F<IN>) -> F<OUT>>>
//         where
//             Func: FnMut(F<OUT>) -> F<OUT>,
//         {
//             process(move |config: &Config, input: Self::Input| f(self.sample(config, input)))
//         }
//     }
// }
//
// #[macro_export]
// macro_rules! impl_wrapper_ext {
//     {
//         pub trait $trait:ident {
//             $($tokens:tt)*
//         }
//     } => {
//         impl<const IN: usize, const OUT: usize, T>
//             $trait<IN, OUT> for T where T: $crate::Process<IN, OUT> {}
//         pub trait $trait<const IN: usize, const OUT: usize>: Process<IN, OUT> + Sized {
//             $($tokens)*
//         }
//     };
// }
