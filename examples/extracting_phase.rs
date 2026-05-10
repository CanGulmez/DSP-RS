/**
 * Extracting the frequency domain features.
 */

use dsp::*;

fn main()
{
	let sample: TimeSample;
	let transformed: FreqSample;
	let mut feature: TimeSample;

	/* Create the cos() sample. */

	sample = signal::cos(25.0, 500.0, 1500.0, 0.0, 16);
	println!("The cos() sample:\n{:?}\n", sample);

	/* Go to the frequency domain. */

	transformed = transform::dft(&sample);

	/* Extracting related features. */

	feature = freq::real(&transformed);
	println!("The extracted real-part:\n{:?}\n", feature);

	feature = freq::imag(&transformed);
	println!("The extracted imaginary-part:\n{:?}\n", feature);

	feature = freq::magnitude(&transformed);
	println!("The extracted magnitude-part:\n{:?}\n", feature);

	feature = freq::phase(&transformed);
	println!("The extracted phase-part (degrees):\n{:?}", feature);
}
