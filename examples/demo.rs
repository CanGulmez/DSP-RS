use dsp_rs::*;

fn main()
{
	// let fsample: [f32; 5] = [1.0, 2.0, 3.0, 4.0, 5.0];
	// let ssample: [f32; 5] = [5.0, 4.0, 3.0, 2.0, 1.0];

	// let result = self::time::add(&fsample, &ssample);

	let sample1: TimeSample = vec![7.8, 4.7, 6.2, 9.7];

	println!("{}", sample1.len());
	
	println!("{:?}", result);
}
