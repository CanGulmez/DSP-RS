use dsp_rs::*;

fn main()
{
	let fsample: TimeSample;
	let ssample: TimeSample;
	let res: TimeSample;
	// let filtered: TimeSample;
	
	fsample = signal::sin(10.0, 100.0, 1500.0, 0.0, 256);
	ssample = signal::sin(100.0, 700.0, 1500.0, 0.0, 256);
	res = time::add(&fsample, &ssample);

	let transformed: FreqSample = transform::dft_real(&res);

	let mag: TimeSample = freq::magnitude(&transformed);

	// let filtered: TimeSample;

	// filtered = filter::fir_high_pass(&res, 300.0, 1500.0, 65);

	// println!("{:?}", res);

	// filtered = filter::fir_low_pass(&sample, 300.0, 1500.0, 9);

	// println!("{:?}", filtered);

	let plot: Plot = Plot { 
		title: String::from("Simple Plot"),
		width: 2.0,
		color: Color::Purple,
		sample: mag
	};
	
	plot::plot(&plot);
}
