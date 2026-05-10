/**
 * Calculate arrival of angle of coming signal.
 */

use dsp::*;

fn main()
{	
	let mut samples: TimeSamples;		/* let's say, four samples */
	
	samples = Vec::new();
	samples.push(signal::sin(5.0, 100.0, 1000.0, 0.0, 256));
	samples.push(signal::sin(15.0, 200.0, 1000.0, 45.0, 256));
	samples.push(signal::sin(25.0, 300.0, 1000.0, 90.0, 256));
	samples.push(signal::sin(35.0, 400.0, 1000.0, 135.0, 256));

	/* Define the 'Arrival' object. */

	let arrival: Arrival = Arrival {
		mics: 4,							/* mic count in the array */
		freq: 500.0,					/* signal frequency */
		radius: 0.2,					/* radius of array in meter */
		sources: 1,						/* signal source count */
		samples: samples
	};
	let angle: u32 = arrival::music(&arrival);

	println!("{}", angle);

}
 