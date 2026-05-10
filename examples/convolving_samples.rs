/**
 * Convolving the time domain samples.
 */

use dsp::*;

fn main()
{
	let fsample: TimeSample;
	let ssample: TimeSample;
	let convolved: TimeSample;

	/* Create the two normal distribution samples. */

	fsample = signal::normal(0.0, 5.0, 16);
	println!("The first sample:\n{:?}\n", fsample);

	ssample = signal::normal(0.0, 1.5, 16);
	println!("The second sample:\n{:?}\n", fsample);

	/* Convolve them... */

	convolved = time::convolve(&fsample, &ssample);
	println!("The convolved sample:\n{:?}\n", convolved);
}
