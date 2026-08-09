
use pyo3::prelude::*;

// ============================================================================================== //

#[pymodule]
fn primes(m: &Bound<'_, PyModule>) -> PyResult<()> {
	m.add_function(wrap_pyfunction!(is_prime, m)?)?;
	m.add_function(wrap_pyfunction!(next_prime, m)?)?;
	m.add_function(wrap_pyfunction!(prime_factors, m)?)?;
	m.add_function(wrap_pyfunction!(co_prime, m)?)?;
    Ok(())
}

// ============================================================================================== //

#[pyfunction]
fn is_prime(n: usize) -> PyResult<bool> {
	if n < 2 { return Ok(false); }

	if n == 2 { return Ok(true); }

	if n % 2 == 0 { return Ok(false); }

	let root: usize = n.isqrt() + 1;
	for divisor in (3..root).step_by(2) {
		if n % divisor == 0 { return Ok(false); }
	}
	
	Ok(true)
}

// ============================================================================================== //

#[pyfunction]
fn next_prime(n: usize) -> PyResult<usize> {
	let mut result: usize = n + 1;
	if result % 2 == 0 {
		result += 1
	}
	while !is_prime(result).unwrap() {
		result += 2;
	}

	Ok(result)
}

// ============================================================================================== //

#[pyfunction]
fn prime_factors(n: usize) -> PyResult<Vec<usize>> {
	if n < 2 { return Ok(vec![]); }
	if is_prime(n).unwrap() { return Ok(vec![n]); }

	let mut result: Vec<usize> = Vec::new();
	let mut reduced: usize = n;
	while reduced > 1 {
		let mut divisor: usize = 2;
		while divisor <= reduced {
			if reduced % divisor == 0 {
				result.push(divisor);
				reduced /= divisor;
				break;
			}
			divisor = next_prime(divisor).unwrap();
		}
	}

	return Ok(result);
}

// ============================================================================================== //

fn gcd(mut a: usize, mut b: usize) -> usize {
	while b != 0 {
		let temp = b;
		b = a % b;
		a = temp;
	}
	a
}

// ============================================================================================== //

#[pyfunction]
fn co_prime(n1: usize, n2: usize) -> PyResult<bool> {
	Ok(gcd(n1, n2) == 1)
}

// ============================================================================================== //