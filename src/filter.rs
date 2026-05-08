/**
 * FIR- and IIR-based filter design operations.
 */

use crate::*;

/**
 * Apply the FIR-based filter to `sample` according to `filter` in time domain.
 */
pub fn fir(sample: &TimeSample, filter: FIRFilter, fc: f64, fs: f64, taps: u32) -> TimeSample
{
	let mut k: f64;
	let m: u32 = (taps - 1) / 2;
	let sum: f64;
	let mut gain: f64 = 0.0;
	let pi: f64 = std::f64::consts::PI;
	let mut coeffs: TimeSample = Vec::new();
	let mut windowed: TimeSample;
	let normalized: TimeSample;

	assert!(fc > 0.0);
	assert!(taps > 1 && taps % 2 == 1);

	/* Calculate the filter coefficients using sinc. */
	for i in 0..taps
	{
		k = (i as i32 - m as i32 ) as f64;
		coeffs.push(if k == 0.0 { 2.0 * fc / fs } 
						else { (2.0 * pi * fc / fs * k).sin() / (pi * k) });
	}
	/* Apply Blackman window to reduce Gibbs phenomenon. */
	windowed = window::blackman(&coeffs);

	/* For high-pass filter, the coefficients must be inversed. */
	if filter == FIRFilter::HighPass 
	{
		for i in 0..taps
		{
			windowed[i as usize] = if i == m { 1.0 - windowed[i as usize] } 
										  else { 0.0 - windowed[i as usize] };
		}
	}
	/* Normalize coefficients to preserve DC gain. */
	if filter == FIRFilter::LowPass
	{
		sum = windowed.iter().sum();
		normalized = windowed.iter().copied().map(|data| { data / sum }).collect();
	}
	else 		/* HighPass */
	{
		for i in 0..taps
		{
			gain += windowed[i as usize] * (if i % 2 == 0 { 1.0 } else { -1.0 });
		}
		normalized = windowed.iter().copied().map(|data| { data / gain }).collect();
	}
	/* Convolve the sample with windowed sinc filter coefficients. */
	time::convolve(sample, &normalized).into_iter().take(sample.len()).collect()
}

/**
 * Apply the FIR-based low-pass filter to `sample` in time domain.
 */
pub fn fir_low_pass(sample: &TimeSample, fc: f64, fs: f64, taps: u32) -> TimeSample
{
	fir(sample, FIRFilter::LowPass, fc, fs, taps)
}

/**
 * Apply the FIR-based high-pass filter to `sample` in time domain.
 */
pub fn fir_high_pass(sample: &TimeSample, fc: f64, fs: f64, taps: u32) -> TimeSample
{
	fir(sample, FIRFilter::HighPass, fc, fs, taps)
}
