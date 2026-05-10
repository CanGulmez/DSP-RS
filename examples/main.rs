use dsp_rs::*;

fn main()
{
	// let fsample: TimeSample;
	// let ssample: TimeSample;
	// let res: TimeSample;
	// let filtered: TimeSample;
	// fsample = signal::sin(10.0, 100.0, 1000.0, 0.0, 256);
	// ssample = signal::sin(100.0, 150.0, 1000.0, 0.0, 256);
	// res = time::add(&fsample, &ssample);
	// let filtered: TimeSample;
	// filtered = filter::fir_low_pass(&res, 110.0, 1000.0, 65);
	// let transformed: FreqSample = transform::dft_real(&filtered);
	// let mag: TimeSample = freq::magnitude(&transformed);
	// let plot: Plot = Plot { 
	// 	title: String::from("Simple Plot"),
	// 	width: 3.0,
	// 	color: Color::Purple,
	// 	sample: filtered
	// };
	// plot::plot(&plot);

	let mut samples: TimeSamples;
	
	samples = Vec::new();
	samples.push(signal::sin(5.0, 100.0, 1000.0, 0.0, 256));
	samples.push(signal::sin(15.0, 200.0, 1000.0, 45.0, 256));
	samples.push(signal::sin(25.0, 300.0, 1000.0, 90.0, 256));
	samples.push(signal::sin(35.0, 400.0, 1000.0, 135.0, 256));

	let arrival: Arrival = Arrival {
		mics: 4,
		freq: 500.0,
		radius: 0.2,
		sources: 1,
		samples: samples
	};
	let res: u32 = arrival::music(&arrival);

	println!("{}", res);

	// let plot: Plot = Plot { 
	// 	title: String::from("Simple Plot"),
	// 	width: 3.0,
	// 	color: Color::Purple,
	// 	sample: res
	// };
	// plot::plot(&plot);

}
 