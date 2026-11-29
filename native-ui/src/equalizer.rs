//! Device-independent profile format shared with the audio engine. No device IDs in exports.
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub const FREQUENCIES: [i32; 10] = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
pub const ACTIONS: [&str; 2] = ["eq-pc-profile", "eq-chat-profile"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Band {
    pub hz: i32,
    pub gain: i32,
    pub q: i32,
    pub kind: i32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Profile {
    pub enabled: i32,
    pub preset: i32,
    pub strength: i32,
    pub auto_gain: i32,
    pub bands: [Band; 10],
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            enabled: 0,
            preset: 1,
            strength: 100,
            auto_gain: 1,
            bands: FREQUENCIES.map(|hz| Band {
                hz,
                gain: 0,
                q: 100,
                kind: 0,
            }),
        }
    }
}
impl Profile {
    pub fn valid(&self) -> bool {
        [self.enabled, self.auto_gain]
            .iter()
            .all(|x| matches!(x, 0 | 1))
            && (0..=8).contains(&self.preset)
            && (0..=100).contains(&self.strength)
            && self.bands.iter().all(|b| {
                (20..=20000).contains(&b.hz)
                    && (-120..=120).contains(&b.gain)
                    && (30..=1000).contains(&b.q)
                    && (0..=2).contains(&b.kind)
            })
    }
    pub fn wire(&self) -> String {
        let mut result = format!(
            "1,{},{},{},{}",
            self.enabled, self.preset, self.strength, self.auto_gain
        );
        use std::fmt::Write;
        for b in &self.bands {
            let _ = write!(result, ",{},{},{},{}", b.hz, b.gain, b.q, b.kind);
        }
        result
    }
    pub fn choose(&mut self, id: i32) {
        if let Some(preset) = presets().iter().find(|p| p.id == id) {
            self.preset = id;
            self.bands = std::array::from_fn(|i| Band {
                hz: FREQUENCIES[i],
                gain: preset.gains[i],
                q: 100,
                kind: 0,
            });
        }
    }
    pub fn coefficients(&self) -> [[f64; 5]; 10] {
        self.bands.map(|b| coefficients(b, self.strength))
    }
    #[cfg(test)]
    pub fn response(&self, hz: f64) -> f64 {
        response(&self.coefficients(), hz)
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: i32,
    pub it: String,
    pub en: String,
    pub help_it: String,
    pub help_en: String,
    pub gains: [i32; 10],
}
pub fn presets() -> &'static [Preset] {
    static PRESETS: OnceLock<Vec<Preset>> = OnceLock::new();
    PRESETS.get_or_init(|| {
        serde_json::from_str(include_str!("../../assets/eq-presets.json"))
            .expect("bundled EQ presets")
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PresetFile {
    pub format: String,
    pub version: u32,
    pub name: String,
    pub profile: Profile,
}
impl PresetFile {
    pub fn new(name: String, profile: Profile) -> Self {
        Self {
            format: "novamix-eq".into(),
            version: 1,
            name,
            profile,
        }
    }
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.len() > 65536 {
            return Err("Equalizer file is too large.".into());
        }
        let mut data: Self =
            serde_json::from_str(text).map_err(|_| "Invalid NovaMix equalizer file.")?;
        if data.format != "novamix-eq"
            || data.version != 1
            || !data.profile.valid()
            || data.name.chars().count() > 80
            || data.name.chars().any(char::is_control)
        {
            return Err("Unsupported or out-of-range equalizer profile.".into());
        }
        // Imported curves are custom; a label never substitutes for validated parameters.
        data.profile.preset = 0;
        Ok(data)
    }
}

// Same RBJ equations as equalizer.hpp, for an accurate native response graph.
pub fn coefficients(b: Band, strength: i32) -> [f64; 5] {
    if b.gain == 0 || strength == 0 {
        return [1., 0., 0., 0., 0.];
    }
    let a = 10f64.powf(f64::from(b.gain * strength) / 40000.);
    let w = std::f64::consts::TAU * f64::from(b.hz) / 48000.;
    let c = w.cos();
    let alpha = w.sin() / (2. * f64::from(b.q) / 100.);
    let (b0, b1, b2, a0, a1, a2) = if b.kind == 0 {
        (
            1. + alpha * a,
            -2. * c,
            1. - alpha * a,
            1. + alpha / a,
            -2. * c,
            1. - alpha / a,
        )
    } else {
        let k = w.sin() * (2. * a).sqrt();
        if b.kind == 1 {
            (
                a * ((a + 1.) - (a - 1.) * c + k),
                2. * a * ((a - 1.) - (a + 1.) * c),
                a * ((a + 1.) - (a - 1.) * c - k),
                (a + 1.) + (a - 1.) * c + k,
                -2. * ((a - 1.) + (a + 1.) * c),
                (a + 1.) + (a - 1.) * c - k,
            )
        } else {
            (
                a * ((a + 1.) + (a - 1.) * c + k),
                -2. * a * ((a - 1.) + (a + 1.) * c),
                a * ((a + 1.) + (a - 1.) * c - k),
                (a + 1.) - (a - 1.) * c + k,
                2. * ((a - 1.) - (a + 1.) * c),
                (a + 1.) - (a - 1.) * c - k,
            )
        }
    };
    [b0 / a0, b1 / a0, b2 / a0, a1 / a0, a2 / a0]
}
pub fn response(coefficients: &[[f64; 5]; 10], hz: f64) -> f64 {
    let w = std::f64::consts::TAU * hz / 48000.;
    let (s, c) = w.sin_cos();
    let (s2, c2) = (2. * w).sin_cos();
    coefficients
        .iter()
        .map(|[b0, b1, b2, a1, a2]| {
            let nr = b0 + b1 * c + b2 * c2;
            let ni = -b1 * s - b2 * s2;
            let dr = 1. + a1 * c + a2 * c2;
            let di = -a1 * s - a2 * s2;
            10. * ((nr * nr + ni * ni) / (dr * dr + di * di).max(1e-30))
                .max(1e-30)
                .log10()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_are_valid_original_profiles() {
        assert_eq!(presets().len(), 8);
        for (index, preset) in presets().iter().enumerate() {
            assert_eq!(preset.id, index as i32 + 1);
            let mut p = Profile::default();
            p.choose(preset.id);
            assert!(p.valid());
            for hz in [20., 100., 1000., 10000., 20000.] {
                assert!(p.response(hz).is_finite());
            }
        }
    }
    #[test]
    fn curve_matches_reference_peak_and_shelves() {
        let mut p = Profile::default();
        p.bands[5].gain = 60;
        assert!((p.response(1000.) - 6.).abs() < 1e-7);
        p.strength = 50;
        assert!((p.response(1000.) - 3.).abs() < 1e-7);
        p.bands[5].kind = 1;
        assert!((p.response(0.) - 3.).abs() < 1e-7);
        p.bands[5].kind = 2;
        assert!((p.response(24000.) - 3.).abs() < 1e-7);
        p.strength = 0;
        assert_eq!(p.response(1000.), 0.);
    }
    #[test]
    fn imports_are_bounded_versioned_and_validated() {
        let original = PresetFile::new("Test".into(), Profile::default());
        let text = serde_json::to_string(&original).unwrap();
        assert_eq!(PresetFile::parse(&text).unwrap().profile.preset, 0);
        assert!(PresetFile::parse(&text.replace("\"version\":1", "\"version\":2")).is_err());
        assert!(PresetFile::parse(&text.replace("\"hz\":31", "\"hz\":0")).is_err());
        assert!(PresetFile::parse(&text.replace("\"gain\":0", "\"gain\":121")).is_err());
        assert!(PresetFile::parse(&" ".repeat(65537)).is_err());
        assert_eq!(Profile::default().wire().split(',').count(), 45);
    }
}
