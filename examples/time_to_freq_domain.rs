/**
 * Time-frequency domain transformations.
 */

use dsp::*;

fn main()
{
	let fsample: TimeSample;
	let ssample: TimeSample;
	let sample: TimeSample;
	let transformed: FreqSample;
	let inversed: TimeSample;

	/* Create two samples and then add with each other. */

	fsample = signal::cos(10.0, 150.0, 2000.0, 0.0, 16);
	ssample = signal::cos(20.0, 800.0, 2000.0, 0.0, 16);
	sample = time::add(&fsample, &ssample);

	println!("The added sample:\n{:?}\n", sample);

	/* Use the Fourier discrete algorithm. */

	transformed = transform::dft(&sample);

	/* Here, you passed to frequency domain. Next, you can 
		appy any frequency domain methods.
		
		As an example, go back to time-domain. */

	inversed = transform::idft(&transformed);

	println!("The inversed sample:\n{:?}", inversed);

	/* 'transformed' and 'inversed' will be same... */
}
