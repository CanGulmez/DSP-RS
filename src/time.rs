/**
 * Time domain digital signal operations.
 */

use rand::{Rng, thread_rng};
use crate::*;

/**
 * Create a sample including random data between `[base, ceil]` 
 * in time domain.
 */
pub fn random(base: f64, ceil: f64, length: u32) -> TimeSample
{
	let mut rng = thread_rng();
	let mut res: TimeSample = Vec::new();

	assert!(length >= 1 && ceil > base);

	for _i in 0..length
	{
		res.push(rng.gen_range(base..ceil));
	}
	res
}

/**
 * Add the `fsample` and `ssample` element-wisely in time domain.
 */
pub fn add(fsample: &TimeSample, ssample: &TimeSample) -> TimeSample
{
	assert!(fsample.len() == ssample.len());
	
	fsample.iter().zip(ssample.iter()).map(|(x, y)| { x + y }).collect()
}

/**
 * Subtract the `ssample` from `fsample` element-wisely in time domain.
 */
pub fn sub(fsample: &TimeSample, ssample: &TimeSample) -> TimeSample
{
	assert!(fsample.len() == ssample.len());

	fsample.iter().zip(ssample.iter()).map(|(x, y)| { x - y }).collect()
}

/**
 * Multiply the `sample` with `scalar` in time domain. 
 */
pub fn scalar_mul(sample: &TimeSample, scalar: f64) -> TimeSample
{
	sample.iter().copied().map(|data| { data * scalar }).collect()
}

/**
 * Multiply the `fsample` and `ssample` element-wisely in time domain.
 */
pub fn dot_mul(fsample: &TimeSample, ssample: &TimeSample) -> TimeSample
{
	assert!(fsample.len() == ssample.len());

	fsample.iter().zip(ssample.iter()).map(|(x, y)| { x * y }).collect()
}

/**
 * Divide the `sample` with `scalar` in time domain.
 */
pub fn scalar_div(sample: &TimeSample, scalar: f64) -> TimeSample
{
	scalar_mul(sample, 1.0 / scalar)
}

/**
 * Shift the `sample` by `shift` value in time domain.
 */
pub fn shift(sample: &TimeSample, shift: i32) -> TimeSample
{
	let len = sample.len();
	let s: usize;
   let mut res = vec![0.0; len];
   
   if shift >= 0 
	{
     s = shift as usize;
     if s < len 
		{
   		res[s..].copy_from_slice(&sample[..len - s]);
   	}
   }
	else 
	{
      s = (-shift) as usize;
      if s < len 
		{
      	res[..len - s].copy_from_slice(&sample[s..]);
      }
   }
   res
}

/**
 * Delay the `sample` by fractional `delay` using linear 
 * interpolation in time domain.
 */
pub fn delay_linear(sample: &TimeSample, delay: f64) -> TimeSample
{
	let mut res: TimeSample = Vec::new();

	for j in 0..sample.len() 
	{
      let shifted = j as f64 + delay;
      let i = shifted as isize;
      let alpha = shifted - (i as f64);
      if i < 0 || (i + 1) >= sample.len() as isize 
		{
         res.push(0.0);
      } 
		else 
		{
         let i = i as usize;
         res.push((1.0 - alpha) * sample[i] + alpha * sample[i + 1]);
      }
   }
	res
}

/**
 * Delay the `sample` by fractional `delay` using 2nd-order 
 * Lagrange interpolation in time domain.
 */
pub fn delay_lagrange(sample: &TimeSample, delay: f64) -> TimeSample
{
	let mut res = Vec::with_capacity(sample.len());
   let len = sample.len() as isize;

   for j in 0..sample.len() 
	{
      let shifted = j as f64 + delay;
      let i = shifted.floor() as isize;
      let alpha = shifted - i as f64;

      if i - 1 < 0 || i >= len || i + 1 >= len 
		{
         res.push(0.0);
      } 
		else 
		{
         let xm = sample[(i - 1) as usize];
         let x0 = sample[i as usize];
         let xp = sample[(i + 1) as usize];
         let value = xm * (alpha * (alpha - 1.0)) * 0.5
                   - x0 * ((alpha + 1.0) * (alpha - 1.0))
                   + xp * (alpha * (alpha + 1.0)) * 0.5;
         res.push(value);
      }
   }
   res
}

/**
 * Compute the absolute of `sample` sequence.
 */
pub fn abs(sample: &TimeSample) -> TimeSample
{
	sample.iter().copied().map(|data| { data.abs() }).collect()
}

/**
 * Return the `index`. data of `sample`. If not found return -1.
 */
pub fn index(sample: &TimeSample, data: f64) -> i32
{
	match sample.iter().position(|&x| { x == data }) { Some(x) => x as i32, _ => -1 }
}

/**
 * Return the max data of `sample`.
 */
pub fn max(sample: &TimeSample) -> f64
{
	sample.iter().fold(f64::NEG_INFINITY, |a, &b| a.max(b))
}

/**
 * Return the min data of `sample`.
 */
pub fn min(sample: &TimeSample) -> f64
{
	sample.iter().fold(f64::INFINITY, |a, &b| a.min(b))
}

/**
 * Return the absolute max data of `sample`.
 */
pub fn abs_max(sample: &TimeSample) -> f64
{
	max(&abs(sample))
}

/**
 * Return the absolute min data of `sample`.
 */
pub fn abs_min(sample: &TimeSample) -> f64
{
	min(&abs(sample))
}

/**
 * Return the max data index of `sample`.
 */
pub fn argmax(sample: &TimeSample) -> i32
{
	index(sample, max(sample))
}

/**
 * Return the min data index of `sample`.
 */
pub fn argmin(sample: &TimeSample) -> i32
{
	index(sample, min(sample))
}

/**
 * Calculate the mean of `sample`.
 */
pub fn mean(sample: &TimeSample) -> f64
{
	sample.iter().sum::<f64>() / sample.len() as f64
}

/**
 * Calculate the standard deviation of `sample`.
 */
pub fn stddev(sample: &TimeSample) -> f64
{
	let m: f64;
	let mut diffs: f64 = 0.0;

	m = mean(sample);
	for i in 0..sample.len()
	{
		diffs += (sample[i] - m).powf(2.0);
	}
	(1.0 / sample.len() as f64 * diffs).sqrt()
}

/**
 * Calculate the energy of `sample`.
 */
pub fn energy(sample: &TimeSample) -> f64
{
	sample.iter().copied().map(|data| { data * data }).sum()
}

/**
 * Calculate the average power of `sample`.
 */
pub fn power(sample: &TimeSample) -> f64
{
	energy(sample) / sample.len() as f64
}

/**
 * Calculate the root mean squared of `sample`.
 */
pub fn rms(sample: &TimeSample) -> f64
{
	power(sample).sqrt()
}

/**
 * Calculate the crest factor of `sample`.
 */
pub fn crest_factor(sample: &TimeSample) -> f64
{
	abs_max(sample) / rms(sample)
}

/**
 * Calculate the skewness of `sample`.
 */
pub fn skewness(sample: &TimeSample) -> f64
{
	sample.iter().copied().map(|data| { ((data - mean(sample)) / 
		stddev(sample)).powf(3.0) }).sum::<f64>() / sample.len() as f64
}

/**
 * Calculate the kurtosis of `sample`.
 */
pub fn kurtosis(sample: &TimeSample) -> f64
{
	let t: f64 = sample.iter().copied().map(|data| { ((data - 
		mean(sample)) / stddev(sample)).powf(4.0) }).sum();
	t / sample.len() as f64 - 3.0
}

/**
 * Calculate the variance of `sample`.
 */
pub fn variance(sample: &TimeSample) -> f64
{
	stddev(sample).powf(2.0)
}

/**
 * Calculate the signal-to-noise ratio (dB) of `signal`.
 */
pub fn snr(fsample: &TimeSample, ssample: &TimeSample) -> f64
{
	10.0 * (power(fsample) / power(ssample)).log10()
}

// /**
//  * Calculate the Shannon entropy (bits) of `signal`.
//  */
// pub fn entropy(sample: &TimeSample, bins: u32) -> f64
// {
// 	0.0
// }

/**
 * Scale the `sample` with `[-scale, scale]` in time domain.
 */
pub fn scale(sample: &TimeSample, scale: f64) -> TimeSample
{
	sample.iter().copied().map(|data| { data / abs_max(sample) * scale }).collect()
}

/**
 * Decrease the sampling rate of `sample` by `factor` in time domain.
 */
pub fn downsample(sample: &TimeSample, factor: u32) -> TimeSample
{
	let len: f64 = (sample.len() as f64 / factor as f64).ceil();
	let mut res: TimeSample = Vec::new();

	assert!(factor > 1 && factor <= sample.len() as u32);

	for i in 0..len as usize
	{
		res.push(sample[i * factor as usize]);
	}
	res
}

/**
 * Increment the sampling rate of `sample` by `factor` in 
 * time domain.
 */
pub fn upsample(sample: &TimeSample, factor: u32) -> TimeSample
{
	let len: usize = sample.len() * factor as usize;
	let mut res: TimeSample = vec![0.0; len];

	assert!(factor > 1 && factor as usize <= sample.len());
	
	for i in 0..sample.len()
	{
		res[i * factor as usize] = sample[i];
		for j in 1..factor as usize 
		{ 
			res[i * factor as usize + j] = 0.0; 
		}
	}
	res
}

/**
 * Detect the peak data in `sample` according to `threshold` 
 * in time domain.
 */
pub fn peaks(sample: &TimeSample, threshold: f64) -> TimeSample
{
	let mut res: TimeSample = Vec::new();
	let mut data: f64;

	res.push(0.0);
	for i in 1..sample.len() - 1
	{
		data = if sample[i] > sample[i - 1] && 
					 sample[i] > sample[i + 1] && 
					 sample[i] > threshold { sample[i] } 
				 else { 0.0 };
		res.push(data);
	}
	res.push(0.0);
	res
}

/**
 * Clip the `sample` between `[base, ceil]` in time domain.
 */
pub fn clip(sample: &TimeSample, base: f64, ceil: f64) -> TimeSample
{
	sample.iter().copied().map(|data| { 
		if data <= base { base } 
		else if data >= ceil { ceil } 
		else { data } })
	.collect()
}

/**
 * Convolve the `fsample` and `ssample` fully with each other in time domain.
 */
pub fn convolve(fsample: &TimeSample, ssample: &TimeSample) -> TimeSample
{
	let mut res: TimeSample = vec![0.0; fsample.len() + ssample.len() - 1];

	for i in 0..fsample.len()
	{
		for j in 0..ssample.len()
		{
			res[i + j] += fsample[i] * ssample[j];
		}
	}
	res
}

/**
 * Correlate the `sample` sequnce fully with itself in time domain.
 */
pub fn auto_corr(sample: &TimeSample) -> TimeSample
{
	let len = sample.len();
   let mut res = vec![0.0; 2 * len - 1];
   
   for lag in -(len as i32 - 1)..(len as i32) 
	{
      let shifted = shift(sample, lag);
      let multiplied = dot_mul(sample, &shifted);
      let sum: f64 = multiplied.iter().sum();
      res[(lag + len as i32 - 1) as usize] = sum;
   }
   res
}
 
/**
 * Correlate the `sample` negatively with itself in time domain.
 */
pub fn auto_corr_neg(sample: &TimeSample) -> TimeSample
{
	let correlated: TimeSample = auto_corr(sample);
	correlated.iter().copied().take(correlated.len() / 2 + 1).collect()
}

/**
 * Correlate the `sample` positively with itself in time domain.
 */
pub fn auto_corr_pos(sample: &TimeSample) -> TimeSample
{
	let correlated: TimeSample = auto_corr(sample);
	correlated.iter().copied().skip(correlated.len() / 2 + 1).collect()
}

/**
 * Correlate the `fsample` (will be fixed) and `ssample` (will be shifted) 
 * fully in time domain.
 */
pub fn cross_corr(fsample: &TimeSample, ssample: &TimeSample) -> TimeSample
{
	let len = fsample.len();
   let mut res = vec![0.0; 2 * len - 1];

	assert!(fsample.len() == ssample.len());
   
   for lag in -(len as i32 - 1)..(len as i32) 
	{
      let shifted = shift(ssample, lag);
      let multiplied = dot_mul(fsample, &shifted);
      let sum: f64 = multiplied.iter().sum();
      res[(lag + len as i32 - 1) as usize] = sum;
   }
   res
}
 
/**
 * Correlate the `fsample` (will be fixed) with `ssample` (will be shifted) 
 * negatively in time domain.
 */
pub fn cross_corr_neg(fsample: &TimeSample, ssample: &TimeSample) -> TimeSample
{
	let correlated: TimeSample = cross_corr(fsample, ssample);
	correlated.iter().copied().take(correlated.len() / 2 + 1).collect()
}

/**
 * Correlate the `fsample` (will be fixed) with `ssample` (will be shifted) 
 * positively in time domain.
 */
pub fn cross_corr_pos(fsample: &TimeSample, ssample: &TimeSample) -> TimeSample
{
	let correlated: TimeSample = cross_corr(fsample, ssample);
	correlated.iter().copied().skip(correlated.len() / 2 + 1).collect()
}
