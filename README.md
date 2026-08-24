# WeatherSpect

A modern Rust port of Kirk Baucom's
[WeatherSpect](https://robobunny.com/projects/weatherspect/html/): a colorful
ASCII animation of the weather outside, with wandering animals, vehicles, and
seasonal visitors.

The original Weather Underground scraper no longer works. This port uses
[Open-Meteo](https://open-meteo.com/) for worldwide geocoding and weather data;
no account or API key is required for non-commercial use. Successful responses
are cached so a temporary outage can fall back to the last known weather.

## Run

```sh
cargo run --release -- --location "Raleigh, NC"
cargo run --release -- --latitude 35.78 --longitude -78.64
```

Weather can be exercised without a network connection:

```sh
cargo run -- --demo storm
cargo run -- --demo snow --units metric --entities 8
```

Use `q` or Escape to quit, `h` for help, `w` for detailed weather, `u` to
update, `r` to rebuild the scene, and `p` or Space to pause. Run
`weatherspect --help` for all options. `WEATHERSPECT_LOCATION` can provide the
default location.

## Weather mapping

Open-Meteo's WMO weather codes drive clear/cloudy skies, fog, drizzle, rain,
sleet, snow, showers, thunderstorms, and hail. Cloud cover controls the number
of clouds, wind controls their speed, and local sunrise/sunset determine the
sun's path. Moon phase is calculated locally.

## Build and test

```sh
cargo build --release --locked
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
```

## Credit and license

[Kirk Baucom](https://robobunny.com/) created
[WeatherSpect](https://robobunny.com/projects/weatherspect/html/) and its
original animation. This Rust port would not exist without his wonderfully
strange, characterful terminal weather world. The artwork also carries credits
from the original project to Kevin Ferree, Hayley Wakenshaw, Joan Stark, and
other named or unknown artists.

The port includes the classic environment, trees and fruit, weather effects,
seasonal art, creatures, vehicles, actor paths, frame rates, spawn behavior,
and depth relationships. The parity inventory is recorded in `AUDIT.md`. The
original Perl source is not bundled with this repository; visit Kirk's project
page above for the original WeatherSpect.

GPL-2.0-or-later. Original copyrights remain with their authors. Rust port
changes are distributed under the same license.
