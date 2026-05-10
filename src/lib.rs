/**
 * Digital Signal Processing in Rust
 */

/* Global constants */

pub const MAX_MICS: u8 = 24;
pub const MAX_SOURCES: u8 = 8;
pub const SOUND_SPEED: f64 = 343.0;		/* m/s */
pub const PLOT_MARGIN: f64 = 40.0;		/* pixel */
pub const PLOT_GRID: f64 = 20.0;			/* pixel */
const PLOT_ID: &str = "com.example.dsp-rs";

/* User-defined data types */

pub type ComplexData = [f64; 2];
pub type TimeSample = Vec<f64>;
pub type TimeSamples = Vec<TimeSample>;
pub type FreqSample = Vec<ComplexData>;

/* User-defined enumerations */

#[derive(PartialEq, PartialOrd, Copy, Clone)]
pub enum Color { Black = 1, Red, Green, Blue, Yellow, Magenta, 
					  Cyan, Orange, Pink, Brown, Purple, Silver, Gold }

#[derive(PartialEq, PartialOrd)]
pub enum FIRFilter { LowPass = 1, HighPass }

#[derive(PartialEq, PartialOrd)]
pub enum IIRFilter { LowPass = 1, HighPass, BandPass, BandStop }

/* User-defined structures */

pub struct Arrival
{
	pub mics: u8,					/* mics in phased array */
	pub radius: f64,				/* radius in meters */
	pub freq: f64,					/* signal frequency in hertz */
	pub sources: u8,				/* number of sources */
	pub samples: TimeSamples 	/* cascaded signal data */
}

pub struct Beamform
{
	pub mics: u8,					/* mics in phased array */
	pub fs: f64,					/* sampling frequency in hertz */
	pub radius: f64,				/* radius in meters */
	pub theta: f64,				/* arrival angle in degrees */
	pub samples: TimeSamples	/* cascaded signal data */
}

pub struct Plot
{
	pub title: String,			/* plot name */
	pub width: f64,				/* plot line width */
	pub color: Color,				/* plot line color */
	pub sample: TimeSample		/* sample to be plotted */
}

/* Helper functions */

/**
 * Convert the degree to radian.
 */
pub fn deg_to_rad(deg: f64) -> f64
{
	deg * std::f64::consts::PI / 180.0
}

/**
 * Convert the radian to degree.
 */
pub fn rad_to_deg(rad: f64) -> f64
{
	rad * 180.0 / std::f64::consts::PI
}

/**
 * Compute the bessel j0 formula.
 */
fn j0(x: f64) -> f64 
{
	let x_half = x / 2.0;
   let mut term = 1.0;
   let mut sum = 1.0;
   let mut k = 1;

   if x == 0.0
	{
		return 1.0;
	}
	loop 
	{
      term *= (x_half / k as f64).powi(2);
      let next_sum = sum + term;
      if next_sum == sum 
		{
			break;
		}
      sum = next_sum;
      k += 1;
   }
   sum
}

/**
 * Assert the 'Beamform' object.
 */
pub fn assert_beamform(beamform: &Beamform) -> ()
{
	/* Make sure that the attributes are in proper ranges. */
	assert!(beamform.mics >= 1 && beamform.mics <= MAX_MICS);
	assert!(beamform.fs > 0.0 && beamform.radius > 0.0);

	/* Make sure that the mic count is equal to sample count. */
	assert!(beamform.mics == beamform.samples.len() as u8);

	/* Make sure that each sample has same fixed length. */
	let flen: usize = beamform.samples[0].len();
	for i in 1..beamform.mics as usize
	{
		assert!(flen == beamform.samples[i].len());
	}
}

/**
 * Assert the 'Arrival' object.
 */
pub fn assert_arrival(arrival: &Arrival) -> ()
{
	/* Make sure that the attributes are in proper ranges. */
	assert!(arrival.mics >= 1 && arrival.mics <= MAX_MICS);
	assert!(arrival.freq > 0.0 && arrival.radius > 0.0);
	assert!(arrival.sources >= 1 && arrival.sources <= MAX_SOURCES);
	assert!(arrival.mics > arrival.sources);

	/* Make sure that the mic count is equal to sample count. */
	assert!(arrival.mics == arrival.samples.len() as u8);

	/* Make sure that each sample has same fixed length. */
	let flen: usize = arrival.samples[0].len();
	for i in 1..arrival.mics as usize
	{
		assert!(flen == arrival.samples[i].len());
	}
}

/* Costum library modules */

pub mod arrival;
pub mod beamform;
pub mod time;
pub mod filter;
pub mod freq;
pub mod plot;
pub mod signal;
pub mod transform;
pub mod window;
