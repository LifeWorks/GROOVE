//! Saved-coordinate access and display-only orthographic sphere shading.
use super::error;
use nerdss_rs::analysis::{saved_atoms, CenterFrame, SavedAtom, SavedXyz};
use pyo3::{prelude::*, types::PyBytes};
use std::{collections::BTreeMap, path::PathBuf};

#[pyfunction]
fn pdb_atoms(py: Python<'_>, path: PathBuf) -> PyResult<Vec<SavedAtom>> {
    py.detach(move || saved_atoms(&path).map_err(error))
}

#[pyclass(module = "groove._native")]
struct XyzCenters(SavedXyz);

#[pymethods]
impl XyzCenters {
    #[new]
    fn new(path: String, sites: BTreeMap<String, usize>) -> PyResult<Self> {
        SavedXyz::open(path, sites).map(Self).map_err(error)
    }
    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }
    fn __next__(&mut self, py: Python<'_>) -> PyResult<Option<CenterFrame>> {
        py.detach(|| self.0.next_frame().map_err(error))
    }
}

type Sphere = ([f64; 3], f64, [u8; 3]);

// Draw the visible surface at pixel centers. All distances here are projected pixels.
fn shade(width: usize, height: usize, spheres: Vec<Sphere>) -> PyResult<Vec<u8>> {
    let mut canvas = vec![0; 4 * width * height];
    let mut front = vec![f64::NEG_INFINITY; width * height];
    for ([cx, cy, cz], radius, color) in spheres {
        if ![cx, cy, cz, radius].iter().all(|v| v.is_finite()) || radius <= 0. {
            return Err(error(
                "expected finite screen coordinates and a positive radius",
            ));
        }
        let r = radius.max(0.75);
        let span =
            |a: f64, limit: usize| (a - r).floor() as usize..((a + r).ceil() as usize).min(limit);
        for y in span(cy, height) {
            let dy = (y as f64 + 0.5 - cy) / r;
            for x in span(cx, width) {
                let dx = (x as f64 + 0.5 - cx) / r;
                let z = 1. - dx * dx - dy * dy;
                if z < 0. {
                    continue;
                }
                let nz = z.sqrt();
                let depth = cz + r * nz;
                let index = y * width + x;
                if depth <= front[index] {
                    continue;
                }
                front[index] = depth;
                let light = (0.8 * nz - 0.36 * dx - 0.48 * dy).max(0.);
                let high = 85. * light.powi(19);
                let pixel = &mut canvas[index * 4..][..4];
                for (dst, base) in pixel.iter_mut().zip(color) {
                    *dst = (f64::from(base) * (0.43 + 0.57 * light) + high).round() as u8;
                }
                pixel[3] = 255;
            }
        }
    }
    Ok(canvas)
}

#[pyfunction]
fn spheres(
    py: Python<'_>,
    width: usize,
    height: usize,
    points: Vec<Sphere>,
) -> PyResult<Bound<'_, PyBytes>> {
    if width == 0 || height == 0 || width.saturating_mul(height) > 64_000_000 {
        return Err(error(
            "choose a positive frame size with at most 64 megapixels after supersampling",
        ));
    }
    let pixels = py.detach(move || shade(width, height, points))?;
    Ok(PyBytes::new(py, &pixels))
}

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(pdb_atoms, m)?)?;
    m.add_function(wrap_pyfunction!(spheres, m)?)?;
    m.add_class::<XyzCenters>()?;
    Ok(())
}
