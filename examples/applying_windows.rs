/**
 * Applying the various window operations onto a sample.
 */

use dsp::*;

fn main()
{
	let sample: TimeSample;		/* an example sample */

	sample = signal::normal(0.0, 50.0, 16);

	println!("The normal sample:\n{:?}\n", sample);

	/* Apply windows */

	let mut res: TimeSample;

	res = window::hamming(&sample);		/* Hamming window */
	println!("Hamming windowed sample:\n{:?}\n", res);

	res = window::hanning(&sample);		/* Hanning window */
	println!("Hanning windowed sample:\n{:?}\n", res);

	res = window::blackman(&sample);		/* Blackman window */
	println!("Blackman windowed sample:\n{:?}", res);
}
