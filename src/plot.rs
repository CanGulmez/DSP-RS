/**
 * Plotting operations.
 */

use crate::*;
use gtk4::*;
use gtk4::prelude::*;
use cairo::*;
use std::rc::*;

const PLOT_ID: &str = "com.github.CanGulmez";

/**
 * Plot the `plot` including the sample and related metadata.
 */
pub fn plot(plot: &Plot) -> ()
{
	let app: Application;

	/* Create a new plot without the reference. */
	let plot = Rc::new( Plot {
		title: plot.title.clone(), width: plot.width,
		color: plot.color, sample: plot.sample.clone()
	});

	/* Create the minimal GTK4 application. */
	app = Application::builder().application_id(PLOT_ID).build();

	app.connect_activate(move |app| __plot_activate(app, plot.clone()));
	app.run();
}

pub fn __plot_activate(app: &Application, plot: Rc<Plot>) -> ()
{
	let window: ApplicationWindow;
	let drawing_area: DrawingArea;
	let cloned: Rc<Plot> = plot.clone();
	
	/* Create a drawing area. */
	drawing_area = DrawingArea::builder().hexpand(true)
		.vexpand(true).build();
	drawing_area.set_draw_func(move | area, cr, width, height | 
		__plot_drawing_area(area, &cloned, cr, width, height));

	/* Create a new window and then attach it to the application. */
	window = ApplicationWindow::builder().application(app)
		.title("Simple Plot").maximized(true).child(&drawing_area).build();

	window.present();
}

pub fn __plot_drawing_area(area: &DrawingArea, plot: &Plot, cr: &cairo::Context, 
									width: i32, height: i32) -> ()
{
	/* Set the background color. */
	cr.set_source_rgb(1.0, 1.0, 1.0);
	cr.paint().unwrap();

	__plot_frame(cr, width, height);	
	__plot_grid(cr, width, height);	
	__plot_label_x(cr, plot, width, height);	
	__plot_label_y(cr, width, height);	
	__plot_indices(cr, plot, width, height);	
	__plot_sample_data(cr, plot, width, height);	
}

pub fn __plot_frame(cr: &cairo::Context, width: i32, height: i32) -> ()
{
	/* Draw the plot frame. */
	cr.set_source_rgb(0.0, 0.0, 0.0);
	cr.set_line_width(3.0);
	
	cr.move_to(PLOT_MARGIN, PLOT_MARGIN / 2.0);
	cr.line_to(PLOT_MARGIN, height as f64 - PLOT_MARGIN);
	cr.move_to(PLOT_MARGIN, height as f64 - PLOT_MARGIN);
	cr.line_to(width as f64 - PLOT_MARGIN / 2.0, height as f64 - PLOT_MARGIN);
	cr.move_to(width as f64 - PLOT_MARGIN / 2.0, height as f64 - PLOT_MARGIN);
	cr.line_to(width as f64 - PLOT_MARGIN / 2.0, PLOT_MARGIN / 2.0);
	cr.move_to(width as f64 - PLOT_MARGIN / 2.0, PLOT_MARGIN / 2.0);
	cr.line_to(PLOT_MARGIN, PLOT_MARGIN / 2.0);
	cr.stroke().unwrap();
}

pub fn __plot_grid(cr: &cairo::Context, width: i32, height: i32) -> ()
{
	let middle: i32;
	let margin: i32 = PLOT_MARGIN as i32;
	let grid: i32 = PLOT_GRID as i32;
	let mut start: i32;
	let mut end: i32;

	/* Draw the plot vertical grid lines. */
	cr.set_source_rgb(0.3, 0.3, 0.3);
	cr.set_line_width(0.5);

	start  = margin + grid;
	end = width - (margin / 2);
	for i in (start..end).step_by(grid as usize)
	{
		cr.move_to(i as f64, (margin / 2) as f64);
		cr.line_to(i as f64, (height - margin) as f64);
	}
	cr.stroke().unwrap();

	/* Draw the plot horizontal grid lines. */
	start  = (margin / 2) + grid;
	end = height - margin;
	for i in (start..end).step_by(grid as usize)
	{
		cr.move_to(margin as f64, i as f64);
		cr.line_to((width - (margin / 2)) as f64, i as f64);
	}
	cr.stroke().unwrap();

	/* Draw the middle bold horizontal line. */
	cr.set_source_rgb(0.3, 0.3, 0.3);
	cr.set_line_width(1.5);

	middle = (margin / 2) + ((height - (margin * 3 / 2)) / 2);
	cr.move_to(margin as f64, middle as f64);
	cr.line_to((width - (margin / 2)) as f64, middle as f64);
	cr.stroke().unwrap();
}

pub fn __plot_label_x(cr: &cairo::Context, plot: &Plot, width: i32, height: i32) -> ()
{
	let label: String;
	let margin: i32 = PLOT_MARGIN as i32;
	let q: i32;

	/* Put the x-axis label text. */
	cr.set_source_rgb(0.0, 0.0, 0.0);
	cr.select_font_face("Sand", FontSlant::Normal, FontWeight::Normal);
	cr.set_font_size(15.0);

	label = format!("Sample Data ({}-points)", plot.sample.len());

	q = ((width - (margin * 3 / 2)) / 2) - label.len() as i32;
	cr.move_to(q as f64, (height - margin + 20) as f64);
	cr.show_text(&label).unwrap();
}

pub fn __plot_label_y(cr: &cairo::Context, width: i32, height: i32) -> ()
{
	let label: &str;
	let margin: i32 = PLOT_MARGIN as i32;
	let q: i32;

	/* Put the x-axis label text. */
	cr.set_source_rgb(0.0, 0.0, 0.0);
	cr.select_font_face("Sand", FontSlant::Normal, FontWeight::Normal);
	cr.set_font_size(15.0);

	cr.save().unwrap();

	label = "Amplitude";
	q = ((height + (margin * 3 / 2)) / 2) + (label.len() / 2) as i32;

	cr.move_to((margin - 10) as f64, q as f64);
	cr.rotate(-std::f64::consts::PI / 2 as f64 );
	cr.show_text(&label).unwrap();

	cr.restore().unwrap();
}

pub fn __plot_indices(cr: &cairo::Context, plot: &Plot, width: i32, height: i32) -> ()
{
	let max: f64;
	let min: f64;
	let mut label: String;
	let margin: i32 = PLOT_MARGIN as i32;

	cr.set_source_rgb(0.0, 0.0, 0.0);
	cr.select_font_face("Sand", FontSlant::Normal, FontWeight::Normal);
	cr.set_font_size(15.0);

	/* Get the maxi and min data values. */
	max = time::max(&plot.sample);
	min = time::min(&plot.sample);

	/* Put the max sample value. */
	label = format!("{:.3} (max)", max);
	cr.move_to((margin + 4) as f64, (margin / 2 + 15) as f64);
	cr.show_text(&label).unwrap();

	/* Put the min sample value. */
	label = format!("{:.3} (min)", min);
	cr.move_to((margin + 4) as f64, (height - margin - 6) as f64);
	cr.show_text(&label).unwrap();

	/* Put the lowest sample data index. */
	label = format!("{}", 0);
	cr.move_to(margin as f64, (height - margin + 15) as f64);
	cr.show_text(&label).unwrap();

	/* Put the highest sample data index. */
	label = format!("{}", plot.sample.len());
	cr.move_to((width - margin) as f64, (height - margin + 15) as f64);
	cr.show_text(&label).unwrap();
}

pub fn __plot_to_rgb(color: Color) -> (f64, f64, f64)
{
	let mut rgb: (f64, f64, f64) = (0.0, 0.0, 0.0);

	match color
	{
		Color::Black => { rgb.0 = 0.0; rgb.1 = 0.0; rgb.2 = 0.0; },
		Color::White => { rgb.0 = 1.0; rgb.1 = 1.0; rgb.2 = 1.0; },
		Color::Red => { rgb.0 = 1.0; rgb.1 = 0.0; rgb.2 = 0.0; },
		Color::Green => { rgb.0 = 0.0; rgb.1 = 1.0; rgb.2 = 0.0; },
		Color::Blue => { rgb.0 = 0.0; rgb.1 = 0.0; rgb.2 = 1.0; },
		Color::Yellow => { rgb.0 = 1.0; rgb.1 = 1.0; rgb.2 = 0.0; },
		Color::Magenta => { rgb.0 = 1.0; rgb.1 = 0.0; rgb.2 = 1.0; },
		Color::Cyan => { rgb.0 = 0.0; rgb.1 = 1.0; rgb.2 = 1.0; },
		Color::Orange => { rgb.0 = 1.0; rgb.1 = 0.5; rgb.2 = 0.0; },
		Color::Pink => { rgb.0 = 1.0; rgb.1 = 0.75; rgb.2 = 0.8; },
		Color::Brown => { rgb.0 = 0.65;rgb.1 = 0.16; rgb.2 = 0.16; },
		Color::Purple => { rgb.0 = 0.5; rgb.1 = 0.0; rgb.2 = 0.5; },
		Color::Silver => { rgb.0 = 0.75;rgb.1 = 0.75; rgb.2 = 0.75; },
		Color::Gold => { rgb.0 = 1.0; rgb.1 = 0.84; rgb.2 = 0.0; }
	}
	rgb
}

pub fn __plot_sample_data(cr: &cairo::Context, plot: &Plot, width: i32, height: i32) -> ()
{
	let middle: f64;
	let step: i32;
	let (r, g, b): (f64, f64, f64) = __plot_to_rgb(plot.color);
	let margin: i32 = PLOT_MARGIN as i32;
	let sample: TimeSample;

	cr.set_source_rgb(r, g, b);
	cr.set_line_width(plot.width);

	/* Draw the sample data. */
	middle = ((height - (margin * 3 / 2)) / 2) as f64;
	step = (width - (margin * 3 / 2)) / (plot.sample.len() as i32 - 1);

	/* Scale the sample data between [-middle, middle]. */
	sample = time::scale(&plot.sample, middle - 10.0);

	cr.move_to((margin + 2) as f64, middle + (margin as f64 / 2.0));
	for i in 1..sample.len()
	{
		cr.line_to((margin + (step * i as i32) + 2) as f64,
			middle + (margin as f64 / 2.0) - sample[i - 1]);
	}
	cr.stroke().unwrap();
}
