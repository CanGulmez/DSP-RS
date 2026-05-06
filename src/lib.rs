/**
 * Digital Signal Processing
 */

/* Global constants */

pub const MAX_MICS: u8 = 24;
pub const MAX_SOURCES: u8 = 8;
pub const SOUND_SPEED: f64 = 343.0;		/* m/s */
pub const PLOT_MARGIN: u32 = 40;			/* pixel */
pub const PLOT_GRID: u32 = 20;			/* pixel */

/* User-defined data types */

pub type ComplexData = [f64; 2];
pub type TimeSample = Vec<f64>;
pub type TimeSamples = Vec<TimeSample>;
pub type FreqSample = Vec<ComplexData>;

/* User-defined enumerations */

pub enum Color { Black = 1, White, Red, Green, Blue, Yellow, Magenta, 
					  Cyan, Orange, Pink, Brown, Purple, Silver, Gold }
pub enum FIRFilter { LowPass = 1, HighPass }
pub enum IIRFilter { LowPass = 1, HighPass, BandPass, BandStop }

/* User-defined structures */

pub struct Arrival
{
	mics: u8,					/* mics in phased array */
	radius: f32,				/* radius in meters */
	freq: f32,					/* signal frequency in hertz */
	sources: u8,				/* number of sources */
	samples: TimeSamples 	/* cascaded signal data */
}

pub struct Beamform
{
	mics: u8,					/* mics in phased array */
	freq: f32,					/* signal frequency in hertz */
	radius: f32,				/* radius in meters */
	theta: f32,					/* arrival angle in degrees */
	samples: TimeSamples		/* cascaded signal data */
}

pub struct Plot
{
	title: &str,				/* plot name */
	width: f64,					/* plot line width */
	color: Color,				/* plot line color */
	sample: TimeSample		/* sample to be plotted */
}

/* Helper functions */

pub fn deg_to_rad(deg: f64) -> f64
{
	deg * std::f64::consts::PI / 180.0
}

pub fn rad_to_deg(rad: f64) -> f64
{
	rad * 180.0 / std::f64::consts::PI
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
