/**
 * Filter the time-domain sample.
 */

use dsp::*;

fn main()
{
	let fsample: TimeSample;
	let ssample: TimeSample;
	let sample: TimeSample;
	let mut filtered: TimeSample;

	/* Create two samples and then add with each other. */

	fsample = signal::cos(10.0, 150.0, 2000.0, 0.0, 16);
	ssample = signal::cos(20.0, 800.0, 2000.0, 0.0, 16);
	sample = time::add(&fsample, &ssample);

	println!("The added sample:\n{:?}\n", sample);

	/* Filter it. */

	filtered = filter::fir_low_pass(&sample, 300.0, 2000.0, 65);

	println!("The FIR filtered sample:\n{:?}\n", filtered);

	filtered = filter::iir_low_pass(&sample, 300.0, 2000.0);
	
	println!("The IIR filtered sample:\n{:?}", filtered);

	/* For FIR-based filter, use the odd 'taps'. At real-time
		applications IIR-based filter is more cheaper and useful.
		But it causes the ripples and instabilities. */
}
