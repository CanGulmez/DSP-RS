/**
 * Windowing operations.
 */

use crate::*;

/**
 * Apply the Hamming window to `sample` in time domain.
 */
pub fn hamming(sample: &TimeSample) -> TimeSample
{
	let mut res: TimeSample = Vec::new();

	for i in 0..sample.len()
	{
		res.push((0.54 - 0.46 * ((2.0 * std::f64::consts::PI * 
			i as f64) / (sample.len() as f64 - 1.0)).cos()) * 
			sample[i]);
	}
	res
}

/**
 * Apply the Hanning window to `sample` in time domain.
 */
pub fn hanning(sample: &TimeSample) -> TimeSample
{
	let mut res: TimeSample = Vec::new();

	for i in 0..sample.len()
	{
		res.push(0.5 * (1.0 - ((2.0 * std::f64::consts::PI * 
			i as f64) / (sample.len() as f64 - 1.0)).cos()) * 
			sample[i]);
	}
	res
}

/**
 * Apply the Blackman window to `sample` in time domain.
 */
pub fn blackman(sample: &TimeSample) -> TimeSample
{
	let mut res: TimeSample = Vec::new();

	for i in 0..sample.len()
	{
		res.push((0.42 - 0.5 * ((2.0 * std::f64::consts::PI * 
			i as f64) / (sample.len() as f64 - 1.0)).cos() + 
			0.08 * ((4.0 * std::f64::consts::PI * i as f64) /
			(sample.len() as f64 - 1.0)).cos()) * sample[i]);
	}
	res
}

/**
 * Apply the Kaiser window to `sample` by attenuating 
 * `factor` (dB) in time domain.
 */
pub fn kaiser(sample: &TimeSample, factor: u32) -> TimeSample
{
	let e: f64;
	let mut s: f64;
	let mut res: TimeSample = Vec::new();

	e = if factor <= 21 { 0.0 } 
		 else if factor > 21 && factor < 50 { 0.5842 * (factor as f64 
				- 21.0).powf(0.4) + 0.07886 * (factor as f64 - 21.0) } 
		 else {  0.1102 * (factor as f64 - 8.7) }; 

	for i in 0..sample.len()
	{
		s = (2.0 * i as f64 / (sample.len() as f64 - 1.0) - 1.0).powf(2.0);
		res.push(j0(e * (1.0 - s).sqrt()) / j0(e) * sample[i]);
	}
	res
}
