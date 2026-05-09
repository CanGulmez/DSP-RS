/**
 * Frequency domain signal operations.
 */

use crate::*;

/**
 * Add the `fsample` and `ssample` element-wisely in time domain.
 */
pub fn add(fsample: &FreqSample, ssample: &FreqSample) -> FreqSample
{
	let mut res: FreqSample = Vec::new();

	assert!(fsample.len() == ssample.len());

	for i in 0..fsample.len()
	{
		let real: f64 = fsample[i][0] + ssample[i][0];
		let imag: f64 = fsample[i][1] + ssample[i][1];
		res.push([real, imag]);
	}
	res
}

/**
 * Subtract `ssample` from `fsample` in frequency domain.
 */
pub fn sub(fsample: &FreqSample, ssample: &FreqSample) -> FreqSample
{
	let mut res: FreqSample = Vec::new();

	assert!(fsample.len() == ssample.len());

	for i in 0..fsample.len()
	{
		let real: f64 = fsample[i][0] - ssample[i][0];
		let imag: f64 = fsample[i][1] - ssample[i][1];
		res.push([real, imag]);
	}
	res
}

/**
 * Multiply `sample` with `scalar` in frequency domain.
 */
pub fn scalar_mul(sample: &FreqSample, scalar: f64) -> FreqSample
{
	sample.iter().copied().map(|[re, im]| { [re * scalar, im * scalar] }).collect()	
}

/**
 * Multiply the `fsample` and `ssample` in frequency domain.
 */
pub fn dot_mul(fsample: &FreqSample, ssample: &FreqSample) -> FreqSample
{
	let mut res: FreqSample = Vec::new();

	assert!(fsample.len() == ssample.len());

	for i in 0..fsample.len()
	{
		let real: f64 = fsample[i][0] * ssample[i][0] - fsample[i][1] * ssample[i][1];
		let imag: f64 = fsample[i][0] * ssample[i][1] + fsample[i][1] * ssample[i][0];
		res.push([real, imag]);
	}
	res
}

/**
 * Divide the `sample` by `scalar` in frequency domain.
 */
pub fn scalar_div(sample: &FreqSample, scalar: f64) -> FreqSample
{
	scalar_mul(sample, 1.0 / scalar)
}

/**
 * Extract the real part of `sample`.
 */
pub fn real(sample: &FreqSample) -> TimeSample
{
	sample.iter().copied().map(|[re, _im]| { re }).collect()
}

/**
 * Extract the imaginary part of `sample`.
 */
pub fn imag(sample: &FreqSample) -> TimeSample
{
	sample.iter().copied().map(|[_re, im]| { im }).collect()
}

/**
 * Extract the magnitude part of `sample`.
 */
pub fn magnitude(sample: &FreqSample) -> TimeSample
{
	sample.iter().copied().map(|[re, im]| { (re.powf(2.0) + im.powf(2.0)).sqrt() }).collect()
}

/**
 * Extract the phase part in degrees of `sample`.
 */
pub fn phase(sample: &FreqSample) -> TimeSample
{
	sample.iter().copied().map(|[re, im]| { rad_to_deg(im.atan2(re)) }).collect()
}

/**
 * Calculate the power spectral density of `ind`.th data of `sample`.
 */
pub fn psd(sample: &FreqSample, index: usize) -> f64
{
	assert!(index < sample.len());

	(sample[index][0].powf(2.0) + sample[index][1].powf(2.0)) / sample.len() as f64 
}

/**
 * Calculate the average power of `sample`.
 */
pub fn power(sample: &FreqSample) -> f64
{
	time::power(&transform::idft(&sample))
}

/**
 * Calculate the spectral centroid of `sample`. `fs` refers
 * to sampling rate.
 */
pub fn spectral_centroid(sample: &FreqSample, fs: f64) -> f64
{
	let mut x: f64 = 0.0;
	let mut y: f64 = 0.0;
	let mut freq: f64;
	let magnituded: TimeSample;

	magnituded = magnitude(sample);
	for i in 0..sample.len()
	{
		freq = i as f64 * fs / sample.len() as f64;
		x += freq * magnituded[i];
		y += magnituded[i];
	}
	x / y
}

/**
 * Calculate the spectral flatness of `sample`.
 */
pub fn spectral_flatness(sample: &FreqSample) -> f64
{
	let mag = magnitude(sample);
   let n = mag.len() as f64;
   let sum_log: f64 = mag.iter().map(|&x| x.ln()).sum();
   let geo_mean = (sum_log / n).exp();
   let arith_mean = mag.iter().sum::<f64>() / n;
	
   geo_mean / arith_mean
}

/**
 * Calculate the spectral rolloff of `sample`. `fs` refers to sampling rate. 
 * `threshold` refers to percentage of spectral (0.0 < threshold <= 1.0).
 */
pub fn spectral_rolloff(sample: &FreqSample, threshold: f64, fs: f64) -> f64
{
	let sum: f64;
	let mut cumulative: f64 = 0.0;
	let rolloff: f64;
	let mut freq: f64 = 0.0;
	let magnituded: TimeSample;

	assert!(threshold > 0.0 && threshold <= 1.0);

	magnituded = magnitude(sample);
	sum = magnituded.iter().sum();
	rolloff = sum * threshold;
	for i in 0..sample.len()
	{
		cumulative += magnituded[i];
		if cumulative > rolloff
		{
			freq = i as f64 * fs / sample.len() as f64;
			break;
		}
	}
	freq
}

/**
 * Calculate the total harmonic distortion (%) 
 * of  `sample`. `fs` refers to sampling rate.
 */
pub fn thd(sample: &FreqSample, _fs: f64) -> f64
{
   let magnitudes = magnitude(sample);
   let len = magnitudes.len();
   if len < 2 
	{
   	return 0.0;
   }
   /* Find fundamental frequency bin (skip DC at bin 0) */
   let mut f_bin = 1;
   for i in 2..(len / 2) 
	{
      if magnitudes[i] > magnitudes[f_bin] { f_bin = i; }
   }
   let fundamental_mag = magnitudes[f_bin];
   if fundamental_mag == 0.0 
	{
      return 0.0;
   }
   /* Sum of squares of harmonic magnitudes */
   let mut harmonics_sum = 0.0;
   let max_i = (len / 2) / f_bin;
   for i in 2..=max_i 
	{
      harmonics_sum += magnitudes[i * f_bin].powi(2);
   }
	(harmonics_sum.sqrt() / fundamental_mag) * 100.0
}
