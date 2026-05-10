/**
 * Arrival of angle/direction operations.
 */

use crate::*;
use rgsl::*;

/**
 * Calculate the arrival of angle using multiple signal classification 
 * (MUSIC) algorithm for uniform circular phased array microphones and 
 * return the angle in degrees which has the maximum spectrum value. 
 */
pub fn music(arrival: &Arrival) -> u32
{
	let mics: usize = arrival.mics as usize;
	let sources: usize = arrival.sources as usize;
	let slen: usize = arrival.samples[0].len();

	assert_arrival(arrival);

	/* Allocate the required blocks. */
	let mut x = MatrixF64::new(mics, slen).unwrap();
	let mut r = MatrixF64::new(mics, mics).unwrap();
   let mut eval = VectorF64::new(mics).unwrap();
   let mut evec = MatrixF64::new(mics, mics).unwrap();
   let mut w = EigenSymmetricVWorkspace::new(mics).unwrap();
   let mut en = MatrixComplexF64::new(mics, mics - sources).unwrap();
   let mut a = VectorComplexF64::new(mics).unwrap();
   let mut en_h_a = VectorComplexF64::new(mics - sources).unwrap();
   let mut en_en_h_a = VectorComplexF64::new(mics).unwrap();

	/* Put the all samples into X matrix as for rows are mics 
		and columns are captured samples. */
	for i in 0..mics
	{
		for j in 0..slen
		{
			x.set(i, j, arrival.samples[i][j]);
		}
	}
	/* Compute the covariance matrix: R = (1/N) * X^H */
	blas::level3::dgemm(CblasTranspose::NoTranspose, CblasTranspose::Transpose, 
		1.0 / slen as f64, &x, &x, 0.0, &mut r).unwrap();

	/* Eigenvalue decomposition & sorting. */
	w.symmv(&mut r, &mut eval, &mut evec).unwrap();
   eigen::symmv_sort(&mut eval, &mut evec, EigenSort::ValAsc).unwrap();

	/* Extract noise eigenvectors. */
	for i in 0..mics
	{
		for j in 0..(mics - sources)
		{
			en.set(i, j, &ComplexF64::rect(evec.get(i, j), 0.0));
		}
	}
	/* Compute the spectrum for each angle from 0 to 360 degrees. */
	let mut max_spec = f64::NEG_INFINITY;
   let mut maxangle = 0;

    for theta in 0..360 
	 {
      // Build steering vector a(θ)
      for i in 0..mics
		{
         let phi_i = 2.0 * std::f64::consts::PI * i as f64 / mics as f64;
         let k = 2.0 * std::f64::consts::PI * arrival.freq / SOUND_SPEED;
         let dot = (deg_to_rad(theta as f64) - phi_i).cos();
         let phase = k * arrival.radius * dot;
         a.set(i, &ComplexF64::polar(1.0, -phase));
      }

		let one = ComplexF64::rect(1.0, 0.0);
      let zero = ComplexF64::rect(0.0, 0.0);

      // En^H * a
      blas::level2::zgemv(CblasTranspose::ConjugateTranspose, &one, 
			&en, &a, &zero, &mut en_h_a,).unwrap();

      // En * (En^H * a)
      blas::level2::zgemv(CblasTranspose::NoTranspose, &one,
         &en, &en_h_a, &zero, &mut en_en_h_a).unwrap();

      // a^H * (En * En^H * a) → scalar
      let z = blas::level1::zdotc(&a, &en_en_h_a).unwrap();
      let spectrum = 1.0 / z.real();

      if spectrum > max_spec 
		{
         max_spec = spectrum;
         maxangle = theta;
      }
   }
	maxangle
}
