# Airline Ops Lab

Airline Ops Lab is a Rust simulator for exploring how a runway closure changes a day's flight schedule. It starts at Johannesburg (JNB). Cape Town, Nairobi, Dubai and London Heathrow are route endpoints. The flight times, aircraft identifiers and passenger counts are synthetic.

The same timetable runs twice, once with the arrival runway open all day and once with it closed from 09:00 to 10:00 UTC. The engine queues inbound flights, delays a departure if its aircraft is still turning around, and checks whether a connecting group can reach its next flight. Earlier flights can cause later delays through shared aircraft, crew and passengers. [EUROCONTROL's primer on reactionary delay](https://www.eurocontrol.int/publication/eurocontrol-data-snapshot-20-recovering-flights-and-increasing-delays)

## Run it locally

Use Rust and Cargo with Rust 2024 edition support. The first build may fetch crates. Subsequent runs can use `--offline` once the crates are cached.

```sh
cargo run --locked --quiet
cargo run --locked --quiet -- fixtures/jnb.json
cargo test --locked
```

The CLI writes one JSON object to standard output. It includes the hub, route endpoints, and both scenarios with scheduled and simulated times, flight delay causes and connection outcomes. Pass a fixture path to try a different schedule. A malformed or unsupported fixture gives an error on standard error and a nonzero exit code.

## Compare the two runs

| Movement | Runway open | Runway closed 09:00 to 10:00 UTC |
| --- | --- | --- |
| F01 arrives from Cape Town | 09:10 | 10:00 |
| F02 arrives from Nairobi | 09:20 | 10:05 |
| F06 arrives from Dubai | 10:00 | 10:10 |
| F03 departs for Dubai on F01's aircraft | 10:00 | 10:35 |
| F04 departs for London Heathrow | 10:20 | 10:20 |
| 24 passengers connecting from F02 to F04 | Make the connection | Miss it. They are ready at 10:35. |

The 10:00 arrival is outside the closure window. It still queues behind the two earlier arrivals. The first fixture also demonstrates that a missed connection can occur on a flight that departs on time.

## Worldwide airport catalogue

The [OurAirports snapshot](data/ourairports/README.md) contains 86,475 airport and airfield records and 49,938 landing-surface records, with country and region lookups. Use it to select airports and look up real locations when designing new scenarios. The CLI runs the supplied synthetic timetable and can be run offline without reading the catalogue.

## Model and extension points

- `fixtures/jnb.json` defines the schedule, the closure, arrival spacing, turnaround time and connecting passenger groups. Times are integer minutes from UTC midnight. Scheduled events fit within one day. Simulated delays can carry events into the next day.
- `src/timetable.rs` validates fixtures and links flights to their aircraft rotations and connections. The model allows up to one arrival and one departure per aircraft at the hub.
- `src/simulation.rs` evaluates the baseline and closure. It orders arrivals by scheduled arrival time and breaks ties by flight ID. Each landing reserves the next runway slot according to the fixture's spacing. A departure using an inbound aircraft can only leave after its turnaround. A connection is missed when the group is ready after the onward flight departs.
- `src/simulation/tests.rs` records expectations for the supplied fixture and edge cases.

## Roadmap

1. **Extend JNB operations.** Model runway capacity and gates as separate resources. Add simultaneous demands for a gate and compare their event order against a hand-checked fixture.
2. **Add a second operating airport.** Follow an aircraft back out of JNB and through a second turnaround. Use one event queue so a delayed leg can affect later arrivals and departures at both airports.
3. **Add recovery decisions.** Compare holding, diversions, aircraft swaps and passenger rebooking against the same disruption. Check that aircraft and passengers remain accounted for and that rebooking respects seat capacity.
4. **Scale the network.** Generate a larger synthetic timetable with multiple airports and crews. Record event traces, replay both runs, and measure simulation time and trace size before committing to a global scenario.

Released under the [MIT Licence](LICENSE).
