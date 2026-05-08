/**
 * Fourier- based time-frequency domain conversion operations.
 */

use crate::*;

/**
 * Apply the full discrete Fourier formula to `sample` in 
 * time-to-frequency domain.
 */
pub fn dft(sample: &TimeSample) -> FreqSample
{
	let temp: f64;
	let mut data: ComplexData;
	let mut res: FreqSample = Vec::new();

	temp = 2.0 * std::f64::consts::PI / sample.len() as f64;
	for i in 0..sample.len()
	{
		data = [0.0, 0.0];
		for j in 0..sample.len()
		{
			data[0] += sample[j] * (temp * i as f64 * j as f64).cos();
			data[1] -= sample[j] * (temp * i as f64 * j as f64).sin();
		}
		res.push(data);
	}
	res
}

/**
 * Apply the real-valued discrete Fourier formula 
 * to `sample` sample in time-to-frequency domain.
 */
pub fn dft_real(sample: &TimeSample) -> FreqSample
{
	let len: usize = sample.len() / 2 + 1;
	let transformed: FreqSample;
	let mut res: FreqSample = Vec::new();

	transformed = dft(sample);
	for i in 0..len
	{
		res.push(transformed[i]);
	}
	res
}

/**
 * Apply the inverse discrete Fourier formula  to `sample`  
 * in frequency-to-time domain.
 */
pub fn idft(sample: &FreqSample) -> TimeSample
{
	let mut sum: f64 = 0.0;
	let mut res: TimeSample = Vec::new();
	let mut q: f64;

	for i in 0..sample.len()
	{
		for j in 0..sample.len()
		{
			q = 2.0 * std::f64::consts::PI * i as f64 * j as f64;
			sum += sample[j][0] * (q / sample.len() as f64).cos()
				- sample[j][1] * (q / sample.len() as f64).sin();
		}
		res.push(sum / sample.len() as f64);
		sum = 0.0;
	}
	res
}
