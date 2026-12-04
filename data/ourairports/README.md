# Worldwide airport summaries

[airport-summary.csv](airport-summary.csv) contains 86,474 airport and airfield records. The names and runway counts are derived from the 4 December 2026 OurAirports snapshot. One source row was excluded because the airport name contained a phone-like digit sequence. [Pinned release](https://github.com/davidmegginson/ourairports-data/tree/a61474221b74d1acec6871f8fd18303127723c98)

| Column | Meaning |
| --- | --- |
| `airport_name` | Published airport name. Names can repeat. |
| `runway_count` | Known open runways. The count excludes closed surfaces and marked helipads. Blank means the source has no surface records for the airport. |
| `annual_passengers_millions` | Reported annual passenger traffic, measured in millions of passenger movements. This is historical traffic. |
| `airlines_served` | Semicolon-separated examples of passenger airlines confirmed by the sources below. |

Blank passenger and airline fields mean no figures or names have been confirmed. Runway and passenger numbers are useful for sizing a synthetic scenario. The simulator's timetable and passenger groups are defined in [the JNB fixture](../../fixtures/jnb.json).

## Passenger and airline references

- Dubai International Airport reported 95.2 million passengers for calendar year 2025. Emirates and flydubai are listed in the airport directory. [Annual traffic](https://media.dubaiairports.ae/dxb-sets-global-benchmark-as-record-traffic-become-the-norm/) · [Airline directory](https://dubaiairports.ae/airlines)
- London Heathrow Airport reported 84.5 million passengers for calendar year 2025. Its directory includes Air France and British Airways. [Annual results](https://mediacentre.heathrow.com/pressrelease/detail/24843) · [Airline directory](https://www.heathrow.com/content/heathrow/main/gb/en/airline-contact-info.html)
- Cape Town International Airport lists Airlink and FlySafair. [Airline directory](https://www.airports.co.za/airports/cape-town-international-airport/At-the-airport/airlines)
- Airlink publishes services at O.R. Tambo International Airport. [Airline schedule announcement](https://www.flyairlink.com/news/airlink-summer-schedule)

OurAirports publishes its data to the public domain under the [source notice](LICENSE). [OurAirports data terms](https://ourairports.com/data/)
