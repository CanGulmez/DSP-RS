/**
 * Make beamforming to enchance the signal coming from one
 * direction (theta), while other directions will be suppresed..
 */

use dsp::*;

fn main()
{	
	let mut samples: TimeSamples;		/* let's say, four samples */
	
	samples = Vec::new();
	samples.push(signal::sin(5.0, 100.0, 1000.0, 0.0, 16));
	samples.push(signal::sin(15.0, 200.0, 1000.0, 45.0, 16));
	samples.push(signal::sin(25.0, 300.0, 1000.0, 90.0, 16));
	samples.push(signal::sin(35.0, 400.0, 1000.0, 135.0, 16));

	/* Define the 'Beamform' object. */

	let beamform: Beamform = Beamform {
		mics: 4,							/* mic count in the array */
		fs: 12000.0,					/* sampling frequency */
		radius: 0.2,					/* radius of array in meter */
		theta: 45.0,					/* arrival of angle in degrees */
		samples: samples
	};

	let res: TimeSample = beamform::delay_sum(&beamform);

	println!("The beamformed sample:\n{:?}", res);
}
 