/**
 * Plotting the time-domain sample
 */

use dsp::*;

fn main()
{
	let sample: TimeSample;

	/* Create the normal distribution sample. */

	sample = signal::normal(0.0, 5.0, 16);

	println!("The normal sample:\n{:?}", sample);

	/* Plotting operation is done over 'Plot' object. */

	let plot: Plot = Plot {
		title: String::from("Normal Sample"),	/* plot window name */
		color: Color::Purple,		/* plot line color */
		width: 2.0,						/* plot line width */
		sample: sample					/* sample itself */
	};
	plot::plot(&plot);
}
