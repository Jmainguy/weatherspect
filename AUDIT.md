# WeatherSpect 1.11 parity audit

The behavior of Kirk Baucom's original
[WeatherSpect](https://robobunny.com/projects/weatherspect/html/) is the parity target.

## Engine

- [x] Per-entity path steps `(dx, dy, dz, frame)` and independent animation cadence
- [x] Wrapping, off-screen death, replacement spawning, linked companions, and entity groups
- [x] Numeric Z sorting with original depth relationships
- [x] Original spawn weights and seasonal weight functions
- [x] Exact actor-specific starting positions and forest depth calculation

## Random actors

- [x] Satellite: random direction, speed 2, 0.25 frame cadence
- [x] Plane: matching directional image, speed 2, fixed sky row
- [x] Pac-Man: outbound/return interpolation and directional frame pairs
- [x] Chicken, dog, Segway, helicopter, knight, elephant: direction, speed, cadence
- [x] Mario: run/jump path plus synchronized rolling barrels
- [x] Scooter: directional smoke-cycle path
- [x] Snail: seven-step crawl path
- [x] Rocket: 63-step vertical ignition/launch path
- [x] Car: select one of three vehicles and one direction; never animate between variants
- [x] Ducks: sixteen head/leg frames and fixed rightward travel
- [x] Rabbit: hops followed by full-screen jump arc
- [x] Turtle: crawl, stationary dance, crawl
- [x] Bird: fly to sign, perch, then depart

## Seasonal actors

- [x] Turkey: normal walk plus pumpkin collision/follow behavior
- [x] Ghost: both directions and year-round weighted schedule
- [x] Santa: linked sleigh and Santa entities with distinct frame cadences
- [x] Pumpkin: falling/splat path, spawned by turkey rather than random catalog

## Environment and weather

- [x] Exact signpost and four-frame rotating sign data
- [x] Sun/moon rise-to-set parabolic position and moon phases
- [x] Random trees scaled to terminal area, ten life stages, four fruit variants, depth, and replacement generations
- [x] Cloud count/shape/speed/position derived from cover and wind, with wrapping and variance
- [x] Precipitation cloud and seven scrolling precipitation frames
- [x] Rain intensity/slant, snow, sleet, hail, fog classification, and lightning cadence
- [x] Snowflakes and randomized snowman behavior
- [x] Correct painter order for sky, celestial bodies, clouds, horizon, trees, actors, weather, sign

## Verification

- [x] Unit tests for authored path interpolation, launch profile, lifecycle thresholds, and directional pairing
- [x] Catalog tests preventing variant arrays from being mistaken for animation frames
- [x] Deterministic original-source integrity fixture plus storm and snow PTY smoke tests
- [x] Original-art regeneration, formatting, strict Clippy, tests, and release build
