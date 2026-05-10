/**
 * Well-known signal generation operations.
 */

use crate::*;
use rand::*;
use rand_distr::*;

/**
 * Generate a normal (Gaussian) sample which has `mean` and 
 * `stddev` in time domain.
 */
pub fn normal(mean: f64, stddev: f64, length: usize) -> TimeSample
{
	let mut rng = thread_rng();
	let mut res: TimeSample = Vec::new();
	let normal = Normal::new(mean, stddev).unwrap();

	assert!(length >= 1);

	for _i in 0..length
	{
		res.push(normal.sample(&mut rng));
	}
	res
}

/**
 * Generate AWGN (Additive White Gaussian Noise) sample 
 * which have signal-to-noise ratio `snr` in time domain.
 */
pub fn awgn(sample: &TimeSample, snr: f64) -> TimeSample
{
	let p: f64;
	let s: f64;

	p = time::power(sample);
	s = (p / (10 as f64).powf(snr / 10.0)).sqrt();

	time::add(sample, &normal(0.0, s, sample.len()))
}

/**
 * Generate a sine wave sequence sampled at `fs` frequency  which have
 * amplitude `a`, frequency `fc` and phase angle `theta` (in degrees) in
 * time domain.
 */
pub fn sin(a: f64, fc: f64, fs: f64, theta: f64, length: usize) -> TimeSample
{
	let rad: f64;
	let mut res: TimeSample = Vec::new();

	assert!(fc > 0.0 && fs >= fc * 2.0);

	rad = deg_to_rad(theta);
	for i in 0..length
	{
		res.push(a * (2.0 * std::f64::consts::PI * fc * i as f64 / fs + rad).sin());
	}
	res
}

/**
 * Generate a sinc wave sequence sampled at `fs` frequency  which have
 * amplitude `a`, frequency `fc` and phase angle `theta` (in degrees) in
 * time domain.
 */
pub fn sinc(a: f64, fc: f64, fs: f64, theta: f64, length: usize) -> TimeSample
{
	let rad = deg_to_rad(theta);
   let two_fc = 2.0 * fc;
   let pi = std::f64::consts::PI;
   let mut res = Vec::new();

   for i in 0..length 
	{
      let t = i as f64 / fs;
      let x = two_fc * t;
      let arg = pi * x;
      res.push(if arg.abs() < 1e-9 { a * two_fc } 
					else { a * two_fc * (arg + rad).sin() / arg });
   }
	res
}

/**
 * Generate a cosine wave sample sampled at `fs` frequency  which have
 * amplitude `a`, frequency `fc` and phase angle `theta` (in degrees) in
 * time domain.
 */
pub fn cos(a: f64, fc: f64, fs: f64, theta: f64, length: usize) -> TimeSample
{
	let rad: f64;
	let mut res: TimeSample = Vec::new();

	assert!(fc > 0.0 && fs >= fc * 2.0);

	rad = deg_to_rad(theta);
	for i in 0..length
	{
		res.push(a * (2.0 * std::f64::consts::PI * fc *  i as f64  / fs + rad).cos());
	}
	res
}

/**
 * Generate a impulse sample where `index`.th is `a` and others 
 * are zeros in time domain.
 */
pub fn impulse(a: f64, index: u32, length: usize) -> TimeSample
{
	let mut res: TimeSample = Vec::new();

	assert!(index < length as u32);

	for i in 0..length
	{
		res.push(if i as u32 == index { a } else { 0.0 });
	}
	res
}

/**
 * Generate a step sample where between of `findex` and `sindex` are `a`, 
 * others are zeros in time domain.
 */
pub fn step(a: f64, findex: u32, sindex: u32, length: usize) -> TimeSample
{
	let mut res: TimeSample = Vec::new();

	assert!(findex < length as u32 && sindex < length as u32);

	for i in 0..length
	{
		res.push(if i as u32 >= findex && i as u32 <= sindex { a } else { 0.0 });
	}
	res
}

/**
 * Generate a square wave sample, sampled at `fs` which have
 * amplitude `a`, and frequency `fc` in time domain.
 */
pub fn square(a: f64, fc: f64, fs: f64, length: usize) -> TimeSample
{
	sin(a, fc, fs, 0.0, length).iter().copied()
		.map(|data| if data >= 0.0 { a } else { -a }).collect()
}

/**
 * Generate a sawtooth sample, sampled at `fs` which have amplitude 
 * `a` and frequency `fc` in time domain.
 */
pub fn sawtooth(a: f64, fc: f64, fs: f64, length: usize) -> TimeSample
{
	let mut res: TimeSample = Vec::new();

	assert!(fc > 0.0 && fs >= 2.0 * fc);

	for i in 0..length
	{
		res.push(2.0 * a * ((i as f64 * fc / fs).fract() - 0.5));
	}
	res
}

/**
 * Generate a triangle sample, sampled at `fs` which have amplitude 
 * `a` and frequency `fc` in time domain.
 */
pub fn triangle(a: f64, fc: f64, fs: f64, length: usize) -> TimeSample
{
	let mut t: f64;
	let mut s: f64;
	let mut res: TimeSample = Vec::new();

	assert!(fc > 0.0 && fs > 2.0 * fc);

	for i in 0..length
	{
		t = i as f64 / fs;
		s = 2.0 * (t * fc - (0.5 + t * fc).floor());
		res.push(2.0 * a * s.abs() - a);
	} 
	res
}
