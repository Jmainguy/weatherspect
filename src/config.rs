use std::path::PathBuf;

use clap::{Parser, ValueEnum};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum Units {
    Metric,
    Imperial,
    #[default]
    Both,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum DemoWeather {
    Clear,
    Cloudy,
    Rain,
    Storm,
    Snow,
    Sleet,
    Hail,
    Fog,
}

/// Animate the weather outside in ASCII art.
#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Cli {
    /// City, postal code, or "City, State/Country".
    #[arg(short, long, env = "WEATHERSPECT_LOCATION")]
    pub location: Option<String>,

    /// Latitude; must be paired with --longitude.
    #[arg(long, requires = "longitude", allow_hyphen_values = true)]
    pub latitude: Option<f64>,

    /// Longitude; must be paired with --latitude.
    #[arg(long, requires = "latitude", allow_hyphen_values = true)]
    pub longitude: Option<f64>,

    /// Temperature and wind units shown on the sign.
    #[arg(long, value_enum, default_value_t)]
    pub units: Units,

    /// Number of wandering objects on screen.
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(0..=20))]
    pub entities: u8,

    /// Weather refresh interval in seconds.
    #[arg(long, default_value_t = 600, value_parser = clap::value_parser!(u64).range(60..))]
    pub refresh: u64,

    /// Use a synthetic condition without making network requests.
    #[arg(long, value_enum)]
    pub demo: Option<DemoWeather>,

    /// Do not emit ANSI colors.
    #[arg(long)]
    pub no_color: bool,

    /// Override the cache file location.
    #[arg(long)]
    pub cache: Option<PathBuf>,

    /// Exit after this many seconds (useful for smoke tests).
    #[arg(long, hide = true)]
    pub duration_seconds: Option<u64>,
}

impl Cli {
    pub fn coordinates(&self) -> Option<(f64, f64)> {
        self.latitude.zip(self.longitude)
    }
}
