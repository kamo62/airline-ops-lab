use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

const MINUTES_PER_DAY: u32 = 1440;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    pub hub: String,
    pub arrival_separation: u32,
    pub minimum_turnaround: u32,
    pub closure: Closure,
    pub airports: Vec<Airport>,
    pub flights: Vec<Flight>,
    pub connections: Vec<Connection>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Closure {
    pub airport: String,
    pub start: u32,
    pub end: u32,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Airport {
    pub id: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Flight {
    pub id: String,
    pub aircraft: String,
    pub from: String,
    pub to: String,
    pub scheduled_departure: u32,
    pub scheduled_arrival: u32,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Connection {
    pub inbound: String,
    pub outbound: String,
    pub passengers: u32,
    pub minimum_connection: u32,
}

pub struct HubTimetable {
    pub arrivals: Vec<usize>,
    pub turnarounds: Vec<(usize, usize)>,
    pub connections: Vec<(usize, usize)>,
}

impl HubTimetable {
    pub fn from_fixture(fixture: &Fixture) -> Result<Self, String> {
        let mut airport_ids = HashSet::new();
        for airport in &fixture.airports {
            if airport.id.trim().is_empty()
                || airport.name.trim().is_empty()
                || !airport_ids.insert(airport.id.as_str())
                || !(-90.0..=90.0).contains(&airport.lat)
                || !(-180.0..=180.0).contains(&airport.lon)
            {
                return Err(format!("invalid airport: {}", airport.id));
            }
        }

        if !airport_ids.contains(fixture.hub.as_str()) {
            return Err(format!("unknown hub airport: {}", fixture.hub));
        }
        if fixture.closure.airport != fixture.hub
            || fixture.closure.start >= fixture.closure.end
            || fixture.closure.end > MINUTES_PER_DAY
        {
            return Err("closure must be a nonempty UTC window at the hub within one day".into());
        }
        if fixture.arrival_separation == 0 {
            return Err("arrival separation must be positive".into());
        }
        if fixture.flights.is_empty() {
            return Err("fixture must contain at least one flight".into());
        }

        let mut arrivals = Vec::new();
        let mut flight_ids = HashMap::new();
        let mut aircraft = BTreeMap::new();
        for (index, flight) in fixture.flights.iter().enumerate() {
            if flight.id.trim().is_empty()
                || flight.aircraft.trim().is_empty()
                || flight_ids.insert(flight.id.as_str(), index).is_some()
            {
                return Err(format!(
                    "invalid or duplicate flight identity: {}",
                    flight.id
                ));
            }
            if !airport_ids.contains(flight.from.as_str())
                || !airport_ids.contains(flight.to.as_str())
                || flight.from == flight.to
                || (flight.from != fixture.hub && flight.to != fixture.hub)
            {
                return Err(format!(
                    "flight {} must serve the hub and a known route endpoint",
                    flight.id
                ));
            }
            if flight.scheduled_departure >= flight.scheduled_arrival
                || flight.scheduled_arrival >= MINUTES_PER_DAY
            {
                return Err(format!(
                    "flight {} must have increasing scheduled times within one UTC day",
                    flight.id
                ));
            }

            let (inbound, outbound) = aircraft.entry(&flight.aircraft).or_insert((None, None));
            let movement = if flight.to == fixture.hub {
                arrivals.push(index);
                inbound
            } else {
                outbound
            };
            if movement.replace(index).is_some() {
                return Err(format!(
                    "aircraft {} has multiple movements in the same direction",
                    flight.aircraft
                ));
            }
        }

        arrivals.sort_unstable_by_key(|&index| {
            let flight = &fixture.flights[index];
            (flight.scheduled_arrival, flight.id.as_str())
        });

        let mut turnarounds = Vec::new();
        for (aircraft, (inbound, outbound)) in aircraft {
            if let (Some(inbound), Some(outbound)) = (inbound, outbound) {
                if fixture.flights[inbound].scheduled_arrival
                    > fixture.flights[outbound].scheduled_departure
                {
                    return Err(format!(
                        "aircraft {aircraft} is scheduled to depart before it arrives at the hub"
                    ));
                }
                turnarounds.push((inbound, outbound));
            }
        }

        let mut connections = Vec::new();
        let mut connected_pairs = HashSet::new();
        for connection in &fixture.connections {
            let pair = (&connection.inbound, &connection.outbound);
            let (Some(&inbound), Some(&outbound)) = (
                flight_ids.get(connection.inbound.as_str()),
                flight_ids.get(connection.outbound.as_str()),
            ) else {
                return Err(format!(
                    "connection {} to {} refers to an unknown flight",
                    pair.0, pair.1
                ));
            };
            if connection.passengers == 0
                || !connected_pairs.insert((inbound, outbound))
                || fixture.flights[inbound].to != fixture.hub
                || fixture.flights[outbound].from != fixture.hub
                || fixture.flights[inbound].scheduled_arrival
                    > fixture.flights[outbound].scheduled_departure
            {
                return Err(format!(
                    "invalid or duplicate hub connection {} to {}",
                    pair.0, pair.1
                ));
            }
            connections.push((inbound, outbound));
        }

        Ok(Self {
            arrivals,
            turnarounds,
            connections,
        })
    }
}
