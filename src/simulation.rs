use serde::Serialize;

use crate::timetable::{Airport, Closure, Connection, Fixture, Flight, HubTimetable};

#[cfg(test)]
mod tests;

#[derive(Serialize)]
pub struct Simulation<'a> {
    pub hub: &'a str,
    pub airports: &'a [Airport],
    pub scenarios: [Scenario<'a>; 2],
}

#[derive(Serialize)]
pub struct Scenario<'a> {
    pub id: &'static str,
    pub label: &'static str,
    pub closure: Option<&'a Closure>,
    pub flights: Vec<FlightResult<'a>>,
    pub connections: Vec<ConnectionResult<'a>>,
}

#[derive(Serialize)]
pub struct FlightResult<'a> {
    #[serde(flatten)]
    pub schedule: &'a Flight,
    pub departure: u32,
    pub arrival: u32,
    pub causes: Vec<DelayCause>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DelayCause {
    ArrivalClosure,
    ArrivalCapacity,
    AircraftTurnaround,
}

#[derive(Serialize)]
pub struct ConnectionResult<'a> {
    #[serde(flatten)]
    pub connection: &'a Connection,
    pub ready: u32,
    pub missed: bool,
}

pub fn simulate(fixture: &Fixture) -> Result<Simulation<'_>, String> {
    let timetable = HubTimetable::from_fixture(fixture)?;
    Ok(Simulation {
        hub: &fixture.hub,
        airports: &fixture.airports,
        scenarios: [
            run(fixture, &timetable, "baseline", "Baseline", None)?,
            run(
                fixture,
                &timetable,
                "hub_closure",
                "Arrival runway closure",
                Some(&fixture.closure),
            )?,
        ],
    })
}

fn run<'a>(
    fixture: &'a Fixture,
    timetable: &HubTimetable,
    id: &'static str,
    label: &'static str,
    closure: Option<&'a Closure>,
) -> Result<Scenario<'a>, String> {
    let mut flights: Vec<_> = fixture
        .flights
        .iter()
        .map(|flight| FlightResult {
            schedule: flight,
            departure: flight.scheduled_departure,
            arrival: flight.scheduled_arrival,
            causes: Vec::new(),
        })
        .collect();

    let outside_closure = |time| match closure {
        Some(closure) if (closure.start..closure.end).contains(&time) => closure.end,
        _ => time,
    };
    let mut next_arrival_slot = 0;
    for &index in &timetable.arrivals {
        let flight = &mut flights[index];
        let scheduled_arrival = flight.schedule.scheduled_arrival;
        let after_closure = outside_closure(scheduled_arrival);
        let after_queue = after_closure.max(next_arrival_slot);
        flight.arrival = outside_closure(after_queue);
        if after_closure > scheduled_arrival || flight.arrival > after_queue {
            flight.causes.push(DelayCause::ArrivalClosure);
        }
        if after_queue > after_closure {
            flight.causes.push(DelayCause::ArrivalCapacity);
        }
        next_arrival_slot = time_after(
            flight.arrival,
            fixture.arrival_separation,
            &flight.schedule.id,
        )?;
    }

    for &(inbound, outbound) in &timetable.turnarounds {
        let inbound_arrival = flights[inbound].arrival;
        let flight = &mut flights[outbound];
        let aircraft_ready = time_after(
            inbound_arrival,
            fixture.minimum_turnaround,
            &flight.schedule.id,
        )?;
        if aircraft_ready > flight.departure {
            let journey_time =
                flight.schedule.scheduled_arrival - flight.schedule.scheduled_departure;
            flight.departure = aircraft_ready;
            flight.arrival = time_after(flight.departure, journey_time, &flight.schedule.id)?;
            flight.causes.push(DelayCause::AircraftTurnaround);
        }
    }

    let connections = fixture
        .connections
        .iter()
        .zip(&timetable.connections)
        .map(|(connection, &(inbound, outbound))| {
            let ready = time_after(
                flights[inbound].arrival,
                connection.minimum_connection,
                &connection.inbound,
            )?;
            Ok(ConnectionResult {
                connection,
                ready,
                missed: ready > flights[outbound].departure,
            })
        })
        .collect::<Result<_, String>>()?;

    Ok(Scenario {
        id,
        label,
        closure,
        flights,
        connections,
    })
}

fn time_after(time: u32, minutes: u32, flight: &str) -> Result<u32, String> {
    time.checked_add(minutes)
        .ok_or_else(|| format!("calculated time exceeds supported range on flight {flight}"))
}
