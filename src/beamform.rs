/**
 * Beamforming operations.
 */

use crate::*;

/**
 * Apply delay and sum beamforming for uniform circular phased 
 * array microphones and return the enhanced sample.
 */
pub fn delay_sum(beamform: &Beamform) -> TimeSample
{
	let mut angle: f64;
	let mut q: f64;
	let mut maxdelay: f64 = 0.0;
	let len: usize = beamform.mics as usize;
	let dlen: usize = beamform.samples[0].len();
	let mut delays = vec![0.0; len];
	let mut aligned: TimeSamples = Vec::new();
	let mut res: TimeSample = vec![0.0; dlen];

	assert_beamform(beamform);
	
	/* Calculate the delays between uniform microphones. */
	for i in 0..len
	{
		angle = 2.0 * std::f64::consts::PI * i as f64 / len as f64;
		q = beamform.radius / SOUND_SPEED * beamform.fs;
		delays[i] = q * (angle - deg_to_rad(beamform.theta)).cos();
		if delays[i] > maxdelay
		{
			maxdelay = delays[i];
		}
	}
	/* Make the delays positive (causal system) and then align 
		the beamform according to delays. */
	for i in 0..len
	{
		delays[i] = maxdelay - delays[i];
		aligned.push(time::delay_lagrange(&beamform.samples[i], 
		delays[i]));
	}
	/* Enhance the all samples into one result sample. */
	for i in 0..len
	{
		for j in 0..dlen { res[j] += aligned[i][j]; }
	}
	res
}
