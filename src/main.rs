use clap::Parser;
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{self, DisableLineWrap, EnableLineWrap},
};
use std::{
    io::{self, Write},
    path::Path,
    time::{Duration, Instant},
};
use weatherspect::{
    config::Cli,
    scene::{Overlay, Scene},
    weather::{self, Client, Weather},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let cache = cli
        .cache
        .clone()
        .unwrap_or_else(weather::default_cache_path);
    let mut weather = initial_weather(&cli, &cache)?;
    let mut terminal = TerminalGuard::enter()?;
    let result = run(&mut terminal.out, &cli, &cache, &mut weather);
    result.map_err(Into::into)
}

fn initial_weather(cli: &Cli, cache: &Path) -> Result<Weather, Box<dyn std::error::Error>> {
    if let Some(demo) = cli.demo {
        return Ok(Weather::demo(demo));
    }
    let client = Client::new()?;
    let resolved = if let Some((lat, lon)) = cli.coordinates() {
        (
            cli.location
                .clone()
                .unwrap_or_else(|| format!("{lat:.3}, {lon:.3}")),
            lat,
            lon,
        )
    } else {
        let location = cli
            .location
            .as_deref()
            .ok_or("provide --location, coordinates, or --demo")?;
        client.resolve(location)?
    };
    match client.fetch(resolved.0, resolved.1, resolved.2) {
        Ok(w) => {
            if let Err(e) = w.save(cache) {
                eprintln!("warning: could not update cache: {e}");
            }
            Ok(w)
        }
        Err(network) => match Weather::load(cache) {
            Ok(w) => {
                eprintln!(
                    "warning: {network}; using cached weather from {}",
                    w.fetched_at
                );
                Ok(w)
            }
            Err(_) => Err(network.into()),
        },
    }
}

fn refresh(cli: &Cli, cache: &Path, current: &Weather) -> Result<Weather, String> {
    if cli.demo.is_some() {
        return Ok(current.clone());
    }
    let client = Client::new().map_err(|e| e.to_string())?;
    client
        .fetch(current.place.clone(), current.latitude, current.longitude)
        .inspect(|w| {
            let _ = w.save(cache);
        })
        .map_err(|e| e.to_string())
}

fn run(out: &mut impl Write, cli: &Cli, cache: &Path, weather: &mut Weather) -> io::Result<()> {
    let (w, h) = terminal::size()?;
    let mut scene = Scene::new(w, h, cli.entities, !cli.no_color);
    let mut overlay = Overlay::None;
    let mut paused = false;
    let mut last_update = Instant::now();
    let started = Instant::now();
    let mut status: Option<(String, Instant)> = None;
    loop {
        if cli
            .duration_seconds
            .is_some_and(|d| started.elapsed() >= Duration::from_secs(d))
        {
            return Ok(());
        }
        if last_update.elapsed() >= Duration::from_secs(cli.refresh) {
            match refresh(cli, cache, weather) {
                Ok(new) => {
                    *weather = new;
                    status = Some(("Weather updated".into(), Instant::now()))
                }
                Err(e) => status = Some((format!("Update failed: {e}"), Instant::now())),
            }
            last_update = Instant::now();
        }
        // WeatherSpect 1.11 defaults to frame_delay = 0.2 seconds.
        if event::poll(Duration::from_millis(200))? {
            match event::read()? {
                Event::Key(k) => match k.code {
                    KeyCode::Char('c' | 'd') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok(());
                    }
                    KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                    KeyCode::Char('h') => {
                        overlay = if overlay == Overlay::Help {
                            Overlay::None
                        } else {
                            Overlay::Help
                        }
                    }
                    KeyCode::Char('w') => {
                        overlay = if overlay == Overlay::Weather {
                            Overlay::None
                        } else {
                            Overlay::Weather
                        }
                    }
                    KeyCode::Char('p' | ' ') => paused = !paused,
                    KeyCode::Char('r') => scene.reset(),
                    KeyCode::Char('u') => {
                        match refresh(cli, cache, weather) {
                            Ok(new) => {
                                *weather = new;
                                status = Some(("Weather updated".into(), Instant::now()))
                            }
                            Err(e) => {
                                status = Some((format!("Update failed: {e}"), Instant::now()))
                            }
                        }
                        last_update = Instant::now();
                    }
                    _ => {}
                },
                Event::Resize(nw, nh) => scene.resize(nw, nh),
                _ => {}
            }
        }
        if !paused {
            scene.advance(weather);
        }
        let visible = status
            .as_ref()
            .filter(|(_, at)| at.elapsed() < Duration::from_secs(4))
            .map(|(s, _)| s.as_str());
        scene.render(out, weather, cli.units, overlay, visible)?;
    }
}

struct TerminalGuard {
    out: io::Stdout,
}
impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        let mut out = io::stdout();
        terminal::enable_raw_mode()?;
        execute!(
            out,
            terminal::EnterAlternateScreen,
            cursor::Hide,
            DisableLineWrap
        )?;
        Ok(Self { out })
    }
}
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = execute!(
            self.out,
            EnableLineWrap,
            cursor::Show,
            terminal::LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}
