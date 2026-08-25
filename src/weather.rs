use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use chrono::{Datelike, Local, NaiveDateTime, NaiveTime, Timelike, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::config::DemoWeather;

const FORECAST_URL: &str = "https://api.open-meteo.com/v1/forecast";
const GEOCODE_URL: &str = "https://geocoding-api.open-meteo.com/v1/search";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Weather {
    pub place: String,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
    pub temperature_c: f64,
    pub humidity: u8,
    #[serde(default)]
    pub pressure_hpa: f64,
    pub wind_kph: f64,
    pub wind_direction: f64,
    pub cloud_cover: u8,
    pub precipitation_mm: f64,
    pub weather_code: u16,
    pub is_day: bool,
    pub sunrise: String,
    pub sunset: String,
    pub fetched_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Error)]
pub enum WeatherError {
    #[error("location not found: {0}")]
    LocationNotFound(String),
    #[error("weather service request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("weather service returned incomplete data")]
    Incomplete,
    #[error("cache error: {0}")]
    Cache(#[from] std::io::Error),
    #[error("invalid cached weather: {0}")]
    InvalidCache(#[from] serde_json::Error),
}

#[derive(Deserialize)]
struct GeocodeResponse {
    results: Option<Vec<GeocodeResult>>,
}

#[derive(Deserialize)]
struct GeocodeResult {
    name: String,
    latitude: f64,
    longitude: f64,
    admin1: Option<String>,
    country: Option<String>,
}

#[derive(Deserialize)]
struct ForecastResponse {
    timezone: String,
    current: Current,
    daily: Daily,
}

#[derive(Deserialize)]
struct Current {
    temperature_2m: f64,
    relative_humidity_2m: u8,
    surface_pressure: f64,
    precipitation: f64,
    weather_code: u16,
    cloud_cover: u8,
    wind_speed_10m: f64,
    wind_direction_10m: f64,
    is_day: u8,
}

#[derive(Deserialize)]
struct Daily {
    sunrise: Vec<String>,
    sunset: Vec<String>,
}

pub struct Client {
    http: reqwest::blocking::Client,
}

impl Client {
    pub fn new() -> Result<Self, WeatherError> {
        Ok(Self {
            http: reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(12))
                .user_agent(concat!("weatherspect/", env!("CARGO_PKG_VERSION")))
                .build()?,
        })
    }

    pub fn resolve(&self, query: &str) -> Result<(String, f64, f64), WeatherError> {
        let response: GeocodeResponse = self
            .http
            .get(GEOCODE_URL)
            .query(&[
                ("name", query),
                ("count", "1"),
                ("language", "en"),
                ("format", "json"),
            ])
            .send()?
            .error_for_status()?
            .json()?;
        let result = response
            .results
            .and_then(|mut r| r.drain(..).next())
            .ok_or_else(|| WeatherError::LocationNotFound(query.to_owned()))?;
        let mut parts = vec![result.name];
        if let Some(admin) = result.admin1.filter(|a| a != &parts[0]) {
            parts.push(admin);
        }
        if let Some(country) = result.country {
            parts.push(country);
        }
        Ok((parts.join(", "), result.latitude, result.longitude))
    }

    pub fn fetch(
        &self,
        place: String,
        latitude: f64,
        longitude: f64,
    ) -> Result<Weather, WeatherError> {
        let current = "temperature_2m,relative_humidity_2m,surface_pressure,precipitation,weather_code,cloud_cover,wind_speed_10m,wind_direction_10m,is_day";
        let response: ForecastResponse = self
            .http
            .get(FORECAST_URL)
            .query(&[
                ("latitude", latitude.to_string()),
                ("longitude", longitude.to_string()),
                ("current", current.into()),
                ("daily", "sunrise,sunset".into()),
                ("timezone", "auto".into()),
                ("wind_speed_unit", "kmh".into()),
                ("forecast_days", "1".into()),
            ])
            .send()?
            .error_for_status()?
            .json()?;
        Ok(Weather {
            place,
            latitude,
            longitude,
            timezone: response.timezone,
            temperature_c: response.current.temperature_2m,
            humidity: response.current.relative_humidity_2m,
            pressure_hpa: response.current.surface_pressure,
            wind_kph: response.current.wind_speed_10m,
            wind_direction: response.current.wind_direction_10m,
            cloud_cover: response.current.cloud_cover,
            precipitation_mm: response.current.precipitation,
            weather_code: response.current.weather_code,
            is_day: response.current.is_day == 1,
            sunrise: response
                .daily
                .sunrise
                .first()
                .cloned()
                .ok_or(WeatherError::Incomplete)?,
            sunset: response
                .daily
                .sunset
                .first()
                .cloned()
                .ok_or(WeatherError::Incomplete)?,
            fetched_at: Utc::now(),
        })
    }
}

impl Weather {
    pub fn demo(kind: DemoWeather) -> Self {
        let (code, cloud, precip) = match kind {
            DemoWeather::Clear => (0, 5, 0.0),
            DemoWeather::Cloudy => (3, 92, 0.0),
            DemoWeather::Rain => (63, 86, 2.2),
            DemoWeather::Storm => (95, 100, 8.0),
            DemoWeather::Snow => (73, 95, 1.8),
            DemoWeather::Sleet => (67, 96, 2.0),
            DemoWeather::Hail => (96, 100, 5.0),
            DemoWeather::Fog => (45, 75, 0.0),
        };
        Self {
            place: format!("Demo: {kind:?}"),
            latitude: 0.0,
            longitude: 0.0,
            timezone: "Local".into(),
            temperature_c: if code == 73 { -3.0 } else { 18.0 },
            humidity: 72,
            pressure_hpa: 1013.2,
            wind_kph: if code == 95 { 42.0 } else { 14.0 },
            wind_direction: 245.0,
            cloud_cover: cloud,
            precipitation_mm: precip,
            weather_code: code,
            is_day: true,
            sunrise: "06:30".into(),
            sunset: "19:45".into(),
            fetched_at: Utc::now(),
        }
    }

    pub fn condition(&self) -> &'static str {
        condition_name(self.weather_code)
    }
    pub fn wind_compass(&self) -> &'static str {
        compass(self.wind_direction)
    }
    pub fn temperature_f(&self) -> f64 {
        self.temperature_c * 1.8 + 32.0
    }
    pub fn wind_mph(&self) -> f64 {
        self.wind_kph * 0.621_371
    }
    pub fn local_now(&self) -> NaiveDateTime {
        self.timezone
            .parse::<Tz>()
            .map(|timezone| Utc::now().with_timezone(&timezone).naive_local())
            .unwrap_or_else(|_| Local::now().naive_local())
    }
    pub fn fetched_at_local(&self) -> NaiveDateTime {
        self.timezone
            .parse::<Tz>()
            .map(|timezone| self.fetched_at.with_timezone(&timezone).naive_local())
            .unwrap_or_else(|_| self.fetched_at.with_timezone(&Local).naive_local())
    }
    pub fn moon_phase(&self) -> MoonPhase {
        let now = self.local_now();
        moon_phase(now.year(), now.ordinal())
    }

    pub fn save(&self, path: &Path) -> Result<(), WeatherError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_vec_pretty(self)?)?;
        Ok(())
    }
    pub fn load(path: &Path) -> Result<Self, WeatherError> {
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }
}

pub fn default_cache_path() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("weatherspect/weather.json")
}

pub fn condition_name(code: u16) -> &'static str {
    match code {
        0 => "Clear",
        1 => "Mostly clear",
        2 => "Partly cloudy",
        3 => "Overcast",
        45 | 48 => "Fog",
        51 | 53 | 55 => "Drizzle",
        56 | 57 => "Freezing drizzle",
        61 | 63 | 65 => "Rain",
        66 | 67 => "Sleet",
        71 | 73 | 75 | 77 => "Snow",
        80..=82 => "Rain showers",
        85 | 86 => "Snow showers",
        95 => "Thunderstorm",
        96 | 99 => "Thunderstorm with hail",
        _ => "Unknown",
    }
}

pub fn compass(degrees: f64) -> &'static str {
    const POINTS: [&str; 16] = [
        "N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW",
        "NW", "NNW",
    ];
    POINTS[((degrees.rem_euclid(360.0) / 22.5 + 0.5).floor() as usize) % 16]
}

#[derive(Clone, Copy, Debug)]
pub enum MoonPhase {
    New,
    WaxingCrescent,
    FirstQuarter,
    WaxingGibbous,
    Full,
    WaningGibbous,
    LastQuarter,
    WaningCrescent,
}

pub fn moon_phase(year: i32, ordinal: u32) -> MoonPhase {
    // Simple synodic-month approximation, anchored at the 2000-01-06 new moon.
    let days = (year as f64 - 2000.0) * 365.2425 + ordinal as f64 - 6.0;
    match ((days.rem_euclid(29.530_588_67) / 29.530_588_67 * 8.0) + 0.5).floor() as u8 % 8 {
        0 => MoonPhase::New,
        1 => MoonPhase::WaxingCrescent,
        2 => MoonPhase::FirstQuarter,
        3 => MoonPhase::WaxingGibbous,
        4 => MoonPhase::Full,
        5 => MoonPhase::WaningGibbous,
        6 => MoonPhase::LastQuarter,
        _ => MoonPhase::WaningCrescent,
    }
}

pub fn parse_clock(value: &str) -> Option<NaiveTime> {
    value
        .rsplit('T')
        .next()
        .and_then(|s| NaiveTime::parse_from_str(s, "%H:%M").ok())
}

pub fn celestial_progress(now: NaiveTime, rise: &str, set: &str) -> f64 {
    let Some(rise) = parse_clock(rise) else {
        return 0.5;
    };
    let Some(set) = parse_clock(set) else {
        return 0.5;
    };
    let seconds = |t: NaiveTime| t.num_seconds_from_midnight() as f64;
    ((seconds(now) - seconds(rise)) / (seconds(set) - seconds(rise))).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_wmo_codes() {
        assert_eq!(condition_name(0), "Clear");
        assert_eq!(condition_name(99), "Thunderstorm with hail");
    }
    #[test]
    fn compass_wraps() {
        assert_eq!(compass(0.0), "N");
        assert_eq!(compass(270.0), "W");
        assert_eq!(compass(359.0), "N");
    }
    #[test]
    fn converts_units() {
        let w = Weather::demo(DemoWeather::Clear);
        assert!((w.temperature_f() - 64.4).abs() < 0.01);
    }
    #[test]
    fn formats_fetch_time_in_the_weather_locations_timezone() {
        let mut w = Weather::demo(DemoWeather::Clear);
        w.timezone = "America/New_York".into();
        w.fetched_at = chrono::DateTime::parse_from_rfc3339("2026-08-25T12:24:00Z")
            .unwrap()
            .with_timezone(&Utc);

        assert_eq!(
            w.fetched_at_local()
                .format("%Y-%m-%d %-I:%M %p")
                .to_string(),
            "2026-08-25 8:24 AM"
        );
    }
}
