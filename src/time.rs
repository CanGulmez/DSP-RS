/**
 * Time domain digital signal operations.
 */

use crate::*;

/**
 * Add the `fsample` and `ssample` element-wisely in time domain.
 */
pub fn add(fsample: &TimeSample, ssample: &TimeSample) -> TimeSample
{
	assert!(fsample.len() == ssample.len());

	
}

/**
 * Subtract the `ssample` from `fsample` element-wisely in time domain.
 */
// pub fn sub<const N: usize>(fsample: &[f32; N], ssample: &[f32; N]) -> [f32; N]
// {
// 	assert!(fsample.len() == ssample.len());

// 	let mut result: [f32; N] = [0.0; N];
// 	for i in 0..N
// 	{
// 		result[i] = ssample[i] - fsample[i];
// 	}
// 	result
// }

/**
 * Multiply the `sample` with `scalar` in time domain. 
 */
// pub fn scalar_mul<const N: usize>(sample: &[f32; N], scalar: f32) -> [f32; N]
// {
// 	let mut result: [f32; N] = [0.0; N];
// 	for i in 0..N
// 	{
// 		result[i] = sample[i] * scalar;
// 	}
// 	result
// }

/**
 * Multiply the `fsample` and `ssample` element-wisely in time domain.
 */
// pub fn dot_mul<const N: usize>(fsample: &[f32; N], ssample: &[f32; N]) -> [f32; N]
// {
// 	assert!(fsample.len() == ssample.len());

// 	let mut result: [f32; N] = [0.0; N];
// 	for i in 0..N
// 	{
// 		result[i] = fsample[i] * ssample[i];
// 	}
// 	result
// }

/**
 * Divide the `fsample` by `ssample` element-wisely in time domain.
 */
// pub fn dot_div<const N: usize>(fsample: &[f32; N], ssample: &[f32; N]) -> [f32; N]
// {
// 	assert!(fsample.len() == ssample.len());

// 	let mut result: [f32; N] = [0.0; N];
// 	for i in 0..N
// 	{
// 		result[i] = fsample[i] / ssample[i];
// 	}
// 	result
// }

/**
 * Divide the `sample` with `scalar` in time domain.
 */
// pub fn scalar_div<const N: usize>(sample: &[f32; N], scalar: f32) -> [f32; N]
// {
// 	scalar_mul(sample, 1.0 / scalar)
// }

/**
 * Resize the `sample` with `length` in time domain. If `length` is 
 * bigger than the recent sample size, fills the remaining samples 
 * with zeros.
 */
// pub fn resize<const N: usize>(sample: &[f32; N], length: u32) -> [f32;]
// {
// 	assert!(length > 0);

// 	let mut result: [f32; length] = [0.0; length];
// 	for i in 0..length
// 	{
// 		result[i as usize] = sample[(i * N as u32 / length) as usize];
// 	}
// 	result
// }
 