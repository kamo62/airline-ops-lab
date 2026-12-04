use super::DelayCause::{AircraftTurnaround, ArrivalCapacity, ArrivalClosure};
use super::{DelayCause, Scenario, simulate};
use crate::DEFAULT_FIXTURE;
use crate::timetable::Fixture;

fn default_fixture() -> Fixture {
    serde_json::from_str(DEFAULT_FIXTURE).unwrap()
}

fn movement_times<'a>(scenario: &'a Scenario<'_>) -> Vec<(&'a str, u32, u32, &'a [DelayCause])> {
    scenario
        .flights
        .iter()
        .map(|flight| {
            (
                flight.schedule.id.as_str(),
                flight.departure,
                flight.arrival,
                flight.causes.as_slice(),
            )
        })
        .collect()
}

#[test]
fn matches_the_hand_calculated_jnb_scenarios() {
    let fixture = default_fixture();
    let [baseline, disruption] = simulate(&fixture).unwrap().scenarios;
    assert_eq!(baseline.closure.map(|closure| closure.start), None);
    assert_eq!(
        disruption
            .closure
            .map(|closure| (closure.start, closure.end)),
        Some((540, 600))
    );

    let no_delay: &[DelayCause] = &[];
    assert_eq!(
        movement_times(&baseline),
        [
            ("F01", 435, 550, no_delay),
            ("F02", 320, 560, no_delay),
            ("F03", 600, 1050, no_delay),
            ("F04", 620, 1280, no_delay),
            ("F06", 120, 600, no_delay),
        ]
    );
    assert_eq!(
        movement_times(&disruption),
        [
            ("F01", 435, 600, &[ArrivalClosure][..]),
            ("F02", 320, 605, &[ArrivalClosure, ArrivalCapacity][..]),
            ("F03", 635, 1085, &[AircraftTurnaround][..]),
            ("F04", 620, 1280, no_delay),
            ("F06", 120, 610, &[ArrivalCapacity][..]),
        ]
    );

    let [baseline_connection] = &baseline.connections[..] else {
        panic!("expected one baseline connection cohort");
    };
    let [disrupted_connection] = &disruption.connections[..] else {
        panic!("expected one disrupted connection cohort");
    };
    assert_eq!(baseline_connection.ready, 590);
    assert!(!baseline_connection.missed);
    assert_eq!(disrupted_connection.connection.passengers, 24);
    assert_eq!(disrupted_connection.ready, 635);
    assert!(disrupted_connection.missed);
}

#[test]
fn closure_starts_inclusively_and_the_runway_reopens_at_the_end() {
    let mut fixture = default_fixture();
    fixture.closure.start = 550;
    fixture.closure.end = 560;
    let [_, disruption] = simulate(&fixture).unwrap().scenarios;
    let [first, second, ..] = &disruption.flights[..] else {
        panic!("expected two arrivals");
    };
    assert_eq!(first.arrival, 560);
    assert_eq!(first.causes, [ArrivalClosure]);
    assert_eq!(second.arrival, 565);
    assert_eq!(second.causes, [ArrivalCapacity]);
}

#[test]
fn a_runway_slot_during_closure_is_deferred_until_reopening() {
    let mut fixture = default_fixture();
    fixture.closure.start = 555;
    fixture.flights[1].scheduled_arrival = 554;
    let [baseline, disruption] = simulate(&fixture).unwrap().scenarios;
    assert_eq!(baseline.flights[1].arrival, 555);
    assert_eq!(disruption.flights[1].arrival, 600);
    assert_eq!(
        disruption.flights[1].causes,
        [ArrivalClosure, ArrivalCapacity]
    );
}

#[test]
fn repeated_runs_serialize_to_identical_bytes() {
    let first = default_fixture();
    let second = default_fixture();
    assert_eq!(
        serde_json::to_vec(&simulate(&first).unwrap()).unwrap(),
        serde_json::to_vec(&simulate(&second).unwrap()).unwrap(),
    );
}

#[test]
fn rejects_foreign_runway_closures_and_flights_outside_the_hub() {
    let mut fixture = default_fixture();
    fixture.closure.airport = "CPT".into();
    assert!(
        simulate(&fixture)
            .err()
            .unwrap()
            .contains("window at the hub")
    );

    fixture.closure.airport = "JNB".into();
    fixture.flights[0].to = "NBO".into();
    assert!(
        simulate(&fixture)
            .err()
            .unwrap()
            .contains("F01 must serve the hub")
    );
}

#[test]
fn rejects_invalid_aircraft_pairings_and_connection_references() {
    let mut fixture = default_fixture();
    fixture.flights[2].scheduled_departure = 549;
    assert!(
        simulate(&fixture)
            .err()
            .unwrap()
            .contains("AC-01 is scheduled to depart before it arrives")
    );

    fixture.flights[2].scheduled_departure = 600;
    fixture.connections[0].outbound = "missing-flight".into();
    assert!(
        simulate(&fixture)
            .err()
            .unwrap()
            .contains("refers to an unknown flight")
    );
}
