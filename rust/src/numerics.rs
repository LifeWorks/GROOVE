//! Numerical controls from the optimized solver. Settings belong to one
//! compiled model, including its workers and any added templates.
use crate::input::{finite, Fields, Vec3};
use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tolerance {
    pub abs: f64,
    pub rel: f64,
}

impl Tolerance {
    const fn new(abs: f64, rel: f64) -> Self {
        Self { abs, rel }
    }
    pub fn bound(self, a: f64, b: f64) -> f64 {
        self.abs.max(self.rel * a.abs().max(b.abs()))
    }
    pub fn matches(self, a: f64, b: f64) -> bool {
        a == b || (a - b).abs() < self.bound(a, b)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Integration {
    pub table: Tolerance,
    pub fallback: f64,
    pub tail: f64,
    pub norm: Tolerance,
}

impl Default for Integration {
    fn default() -> Self {
        Self {
            table: Tolerance::new(1e-7, 1e-7),
            fallback: 1e-6,
            tail: 1e-10,
            norm: Tolerance::new(1e-6, 1e-6),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Angles {
    pub same: Tolerance,
    pub rotation: f64,
    pub endpoint: f64,
}

impl Default for Angles {
    fn default() -> Self {
        Self {
            same: Tolerance::new(1e-4, 0.),
            rotation: 1e-8,
            endpoint: 1e-11,
        }
    }
}

impl Angles {
    pub fn keep_pole(self, target: f64, current: f64) -> bool {
        (self.same.matches(target, 0.) || self.same.matches(target, std::f64::consts::PI))
            && self.same.matches(target, current)
    }
    pub fn signed(self, angle: f64, flip: bool) -> f64 {
        if flip && angle > self.endpoint && std::f64::consts::PI - angle > self.endpoint {
            -angle
        } else {
            angle
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Numerics {
    pub enabled: bool,
    pub integration: Integration,
    pub rate: Tolerance,
    pub diffusion: Tolerance,
    pub explicit_flat: f64,
    pub implicit_flat: f64,
    pub angles: Angles,
    pub precision: i32,
}

impl Default for Numerics {
    fn default() -> Self {
        Self {
            enabled: false,
            integration: Integration::default(),
            rate: Tolerance::new(1e-8, 0.),
            diffusion: Tolerance::new(1e-4, 0.),
            explicit_flat: 1e-10,
            implicit_flat: 1e-15,
            angles: Angles::default(),
            precision: 10_000,
        }
    }
}

impl Numerics {
    pub fn named(&self) -> [(&'static str, f64); 17] {
        [
            ("integrationAbsError", self.integration.table.abs),
            ("integrationRelError", self.integration.table.rel),
            ("integrationFallbackError", self.integration.fallback),
            ("integrationTailCutoff", self.integration.tail),
            ("normalizationAbsError", self.integration.norm.abs),
            ("normalizationRelError", self.integration.norm.rel),
            ("tableRateAbsTolerance", self.rate.abs),
            ("tableRateRelTolerance", self.rate.rel),
            ("tableDiffusionAbsTolerance", self.diffusion.abs),
            ("tableDiffusionRelTolerance", self.diffusion.rel),
            ("explicitLipidFlatDiffusion", self.explicit_flat),
            ("implicitLipidFlatDiffusion", self.implicit_flat),
            ("associationSameAngleAbsTolerance", self.angles.same.abs),
            ("associationSameAngleRelTolerance", self.angles.same.rel),
            ("associationRotationTolerance", self.angles.rotation),
            ("associationEndpointSignTolerance", self.angles.endpoint),
            ("vec3DCoordinatePrecision", f64::from(self.precision)),
        ]
    }

    pub fn parse(fields: &mut Fields, optimized: bool) -> Result<Self> {
        let mut n = Self {
            enabled: optimized || fields.keys().any(|k| k.starts_with("numerics")),
            ..Self::default()
        };
        let mut value = |name: &str, target: &mut f64, zero: bool| -> Result<()> {
            let key = format!("numerics{name}");
            if let Some(raw) = fields.remove(&key.to_ascii_lowercase()) {
                *target = finite(&raw).map_err(|e| format!("{key}: {e}"))?;
                if *target < 0. || (!zero && *target == 0.) {
                    let range = if zero { "nonnegative" } else { "positive" };
                    return Err(format!("{key} must be {range}"));
                }
            }
            Ok(())
        };
        let x = &mut n.integration;
        value("IntegrationAbsError", &mut x.table.abs, false)?;
        value("IntegrationRelError", &mut x.table.rel, false)?;
        value("IntegrationFallbackError", &mut x.fallback, false)?;
        value("IntegrationTailCutoff", &mut x.tail, false)?;
        value("NormalizationAbsError", &mut x.norm.abs, false)?;
        value("NormalizationRelError", &mut x.norm.rel, false)?;
        value("ExplicitLipidFlatDiffusion", &mut n.explicit_flat, true)?;
        value("ImplicitLipidFlatDiffusion", &mut n.implicit_flat, true)?;
        value(
            "AssociationRotationTolerance",
            &mut n.angles.rotation,
            false,
        )?;
        value(
            "AssociationEndpointSignTolerance",
            &mut n.angles.endpoint,
            false,
        )?;
        for (name, pair) in [
            ("TableRate", &mut n.rate),
            ("TableDiffusion", &mut n.diffusion),
            ("AssociationSameAngle", &mut n.angles.same),
        ] {
            value(&format!("{name}AbsTolerance"), &mut pair.abs, true)?;
            value(&format!("{name}RelTolerance"), &mut pair.rel, true)?;
            if pair.abs == 0. && pair.rel == 0. {
                return Err(format!("numerics{name} tolerances cannot both be zero"));
            }
        }
        if let Some(s) = fields.remove("numericsvec3dcoordinateprecision") {
            n.precision = s
                .parse()
                .ok()
                .filter(|&p| p > 0)
                .ok_or("numericsVec3DCoordinatePrecision must be a positive integer")?;
        }
        if let Some(key) = fields.keys().find(|k| k.starts_with("numerics")) {
            return Err(format!("unknown numerical setting {key}"));
        }
        Ok(n)
    }

    pub fn spatial_angles(&self) -> Angles {
        let mut settings = self.angles;
        if !self.enabled {
            // Historical three-dimensional projections already select the
            // sign with atan2. The rod path has its own endpoint rule.
            settings.endpoint = 0.;
        }
        settings
    }

    pub fn same_point(&self, a: Vec3, b: Vec3) -> bool {
        if !self.enabled {
            return a == b;
        }
        let p = f64::from(self.precision);
        (0..3).all(|i| (a[i] * p).round() == (b[i] * p).round())
    }

    pub fn flat(&self, z: f64, implicit: bool, historical: bool) -> bool {
        if !self.enabled {
            return historical;
        }
        z.abs()
            < if implicit {
                self.implicit_flat
            } else {
                self.explicit_flat
            }
    }

    pub fn same_table(&self, (d1, k1): (f64, f64), (d2, k2): (f64, f64)) -> bool {
        if !self.enabled {
            return d1 == d2 && k1 == k2;
        }
        self.diffusion.matches(d1, d2) && self.rate.matches(k1, k2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(rows: &[(&str, &str)]) -> Result<Numerics> {
        let mut fields: Fields = rows
            .iter()
            .map(|(k, v)| (format!("numerics{k}").to_lowercase(), v.to_string()))
            .collect();
        let settings = Numerics::parse(&mut fields, false)?;
        assert!(fields.is_empty());
        Ok(settings)
    }

    #[test]
    fn reject_nonfinite_nonpositive_and_degenerate_pairs() {
        for name in [
            "IntegrationAbsError",
            "IntegrationRelError",
            "IntegrationFallbackError",
            "IntegrationTailCutoff",
            "NormalizationAbsError",
            "NormalizationRelError",
            "AssociationRotationTolerance",
            "AssociationEndpointSignTolerance",
        ] {
            for invalid in ["0", "-2", "NaN", "inf"] {
                assert!(parse(&[(name, invalid)]).unwrap_err().contains(name));
            }
        }
        for name in ["TableRate", "TableDiffusion", "AssociationSameAngle"] {
            let abs = format!("{name}AbsTolerance");
            let rel = format!("{name}RelTolerance");
            assert!(parse(&[(&abs, "0"), (&rel, "0")]).is_err());
            assert!(parse(&[(&abs, "0"), (&rel, "0.1")]).is_ok());
            assert!(parse(&[(&rel, "-0.01")]).is_err());
        }
        for bad in ["0", "-1", "0.1", "12x", "NaN"] {
            assert!(parse(&[("Vec3DCoordinatePrecision", bad)]).is_err());
        }
        assert!(parse(&[("IntegrationError", "1")]).is_err());
        assert!(parse(&[("ImplicitLipidFlatDiffusion", "-1")]).is_err());
        assert!(parse(&[("ExplicitLipidFlatDiffusion", "-1")]).is_err());
    }

    #[test]
    fn classification_coordinate_sign_and_angle_controls_are_local() {
        let n = parse(&[
            ("AssociationSameAngleAbsTolerance", "0"),
            ("AssociationSameAngleRelTolerance", "0.01"),
            ("AssociationEndpointSignTolerance", "0.002"),
            ("Vec3DCoordinatePrecision", "100"),
            ("ImplicitLipidFlatDiffusion", "0.01"),
            ("ExplicitLipidFlatDiffusion", "0.1"),
        ])
        .unwrap();
        assert!(n.flat(-0.02, false, false));
        assert!(!n.flat(-0.02, true, true));
        assert!(!n.flat(0.01, true, true));
        assert!(n.same_point([-0.004, 0.004, 0.], [0.; 3]));
        assert!(!n.same_point([-0.005, 0., 0.], [0.; 3]));
        assert!(n.angles.keep_pole(std::f64::consts::PI, 3.13));
        assert!(!n.angles.keep_pole(0., 0.00001));
        assert_eq!(n.angles.signed(0.001, true), 0.001);
        assert_eq!(n.angles.signed(0.003, true), -0.003);
        let original = parse(&[]).unwrap();
        assert!(!original.enabled);
        assert!(!original.same_point([1e-6, 0., 0.], [0.; 3]));
        assert!(original.angles.keep_pole(0., 0.00001));
        assert_eq!(original.angles.signed(0.001, true), -0.001);
    }
}
