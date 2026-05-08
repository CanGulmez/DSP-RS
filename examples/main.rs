use dsp_rs::*;

fn main()
{
	let fsample: TimeSample;
	let ssample: TimeSample;
	let sample: TimeSample;
	let filtered: TimeSample;
	
	fsample = signal::sin(10.0, 100.0, 1500.0, 0.0, 32);
	ssample = signal::sin(100.0, 700.0, 1500.0, 0.0, 32);
	sample = time::add(&fsample, &ssample);

	println!("{:?}\n", fsample);

	filtered = filter::fir_low_pass(&sample, 300.0, 1500.0, 9);

	println!("{:?}", filtered);
}

