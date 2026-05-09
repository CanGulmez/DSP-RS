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

/**
 * Apply the FIR band-pass filter to `sample` in time domain.
 */
pub fn fir_band_pass(sample: &TimeSample, fc1: f64, fc2: f64, fs: f64, taps: u32) -> TimeSample
{
	time::sub(&fir_low_pass(sample, fc2, fs, taps), &fir_low_pass(sample, fc1, fs, taps))
}

/**
 * Apply the FIR band-stop filter to `sample` in time domain.
 */
pub fn fir_band_stop(sample: &TimeSample, fc1: f64, fc2: f64, fs: f64, taps: u32) -> TimeSample
{
	time::sub(&signal::impulse(1.0, 0, sample.len()), &fir_band_pass(sample, fc1, fc2, fs, taps))
}

/**
 * Apply IIR 2nd-order Butterworth filter to `sample` in time domain.
 */
pub fn iir(sample: &TimeSample, filter: IIRFilter, fc: f64, fs: f64, q: f64) -> TimeSample
{
	let w0 = 2.0 * std::f64::consts::PI * fc / fs;
	let cos_w0 = w0.cos();
	let sin_w0 = w0.sin();
	let alpha = sin_w0 / (2.0 * q);
	let (a0, mut b0, mut b1, mut b2, 
		  mut a1, mut a2): (f64, f64, f64, f64, f64, f64);
	let (mut x1, mut x2, mut y1, mut y2): (f64, f64, f64, f64) = (0.0, 0.0, 0.0, 0.0);
	let (mut x, mut y):(f64, f64);
	let mut res: TimeSample = Vec::new();

	assert!(fc > 0.0 && fs / 2.0 > fc);
	assert!(q > 0.5 && q < 100.0);

	/* Calculate the coefficients directly. */
	match filter
	{
		IIRFilter::LowPass => {
      	b0 = (1.0 - cos_w0) / 2.0; b1 = 1.0 - cos_w0;
      	b2 = b0; a0 = 1.0 + alpha;
      	a1 = -2.0 * cos_w0; a2 = 1.0 - alpha;
    	}
    	IIRFilter::HighPass => {
      	b0 = (1.0 + cos_w0) / 2.0; b1 = -(1.0 + cos_w0);
      	b2 = b0; a0 = 1.0 + alpha;
      	a1 = -2.0 * cos_w0; a2 = 1.0 - alpha;
    	}
    	IIRFilter::BandPass => {
      	b0 = alpha; b1 = 0.0; 
			b2 = -alpha; a0 = 1.0 + alpha; 
			a1 = -2.0 * cos_w0; a2 = 1.0 - alpha;
    	}
    	IIRFilter::BandStop => {
      	b0 = 1.0; b1 = -2.0 * cos_w0;
      	b2 = 1.0; a0 = 1.0 + alpha;
      	a1 = -2.0 * cos_w0; a2 = 1.0 - alpha;
		}
	}
	b0 /= a0; b1 /= a0; b2 /= a0; a1 /= a0; a2 /= a0;

	/* Collect the filtered data using IIR coefficients. */
	for i in 0..sample.len()
	{
		x = sample[i];
		y = b0 * x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2;
		res.push(y);

		/* Updaate the coefficients. */
		x2 = x1; x1 = x;
   	y2 = y1; y1 = y;
	}
	res
}

/**
 * Apply 2nd-order Butterworth band-pass filter to 'sample' in time domain.
 */
pub fn iir_low_pass(sample: &TimeSample, fc: f64, fs: f64) -> TimeSample
{
	iir(sample, IIRFilter::LowPass, fc, fs, 0.7071)
}

/**
 * Apply 2nd-order Butterworth high-pass filter to 'sample' in time domain.
 */
pub fn iir_high_pass(sample: &TimeSample, fc: f64, fs: f64) -> TimeSample
{
	iir(sample, IIRFilter::HighPass, fc, fs, 0.7071)
}

/**
 * Apply 2nd-order Butterworth band-pass filter to 'sample' in time domain.
 */
pub fn iir_band_pass(sample: &TimeSample, fc: f64, fs: f64, q: f64) -> TimeSample
{
	iir(sample, IIRFilter::BandPass, fc, fs, q)
}

/**
 * Apply 2nd-order Butterworth band-pass filter to 'sample' in time domain.
 */
pub fn iir_band_stop(sample: &TimeSample, fc: f64, fs: f64, q: f64) -> TimeSample
{
	iir(sample, IIRFilter::BandStop, fc, fs, q)
}

/**
 * Remove DC offset and slow drift from `sample` in time domain.
 */
pub fn dc_block(sample: &TimeSample, fc: f64, fs: f64) -> TimeSample
{
	let w0: f64 = 2.0 * std::f64::consts::PI * fc / fs;
	let b0: f64 = 1.0 / (1.0 + w0);
	let b1: f64 = -b0;
	let a1: f64 = (1.0 - w0) / (1.0 + w0);
	let (mut x, mut y): (f64, f64);
	let (mut x1, mut y1): (f64, f64) = (0.0, 0.0);
	let mut res: TimeSample = Vec::new();

	for i in 0..sample.len()
	{
		x = sample[i];
		y = b0 * x + b1 * x1 - a1 * y1;
		res.push(y);

		/* Update the coefficients. */
		x1 = x; y1 = y;
	}
	res
}
