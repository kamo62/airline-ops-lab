# Worldwide airport catalogue

This snapshot retains every airport and landing-surface record in the OurAirports release committed on 4 December 2026 at 02:53 UTC, pinned to `a61474221b74d1acec6871f8fd18303127723c98`. The airport archive is a curated projection of that release's `airports.csv`; the runways, countries and regions archives retain the original UTF-8 CSV bytes, headers, blank values and line endings. [Pinned release](https://github.com/davidmegginson/ourairports-data/tree/a61474221b74d1acec6871f8fd18303127723c98) · [Canonical upstream airports.csv download](https://raw.githubusercontent.com/davidmegginson/ourairports-data/a61474221b74d1acec6871f8fd18303127723c98/airports.csv)

The curated airport table preserves every source row and its order. In source order, it retains `id`, `ident`, `type`, `name`, `latitude_deg`, `longitude_deg`, `elevation_ft`, `continent`, `iso_country`, `iso_region`, `municipality`, `scheduled_service`, `icao_code`, `iata_code`, `gps_code` and `local_code`. It omits `home_link`, `wikipedia_link` and `keywords` from the header and every row. The pinned canonical download provides the unmodified upstream airport file. This snapshot ships the curated table.

OurAirports releases its data to the public domain. Its original notice is included in [LICENSE](LICENSE). Airline Ops Lab's own code is available under the [MIT Licence](../../LICENSE). [Source terms](https://ourairports.com/data/)

| File | Records | Contents |
| --- | ---: | --- |
| [airports.csv.xz](airports.csv.xz) | 86,475 | Airport names, coordinates, elevation, municipality, aviation codes and scheduled-service flag |
| [runways.csv.xz](runways.csv.xz) | 49,938 | Runways, helipads and other landing surfaces, with dimensions, surface, flags and runway-end details where supplied |
| [countries.csv.xz](countries.csv.xz) | 249 | Country and territory lookups |
| [regions.csv.xz](regions.csv.xz) | 3,987 | Administrative region lookups |

The airport rows span 247 country or territory codes. Of these rows, 4,338 are flagged as having scheduled service. The airport file includes closed facilities, small airfields, heliports, seaplane bases and balloonports. The catalogue reflects what OurAirports has recorded. Runway rows cover 42,486 airports, and 77,421 airport rows have an empty IATA code. Treat blank fields as unknown and use the data for simulation reference. [Upstream field definitions](https://ourairports.com/help/data-dictionary.html)

## Join records and build fixtures

- Use the airport `id` for a persistent internal reference and `ident` for a human-readable cross-reference. `iata_code` and `icao_code` are optional. The simulator's existing fixture labels use IATA codes for its five airports.
- Join `runways.airport_ref` to `airports.id`. `runways.airport_ident` can cross-check the join. Join the airport's `iso_country` and `iso_region` to the corresponding lookup table's `code`.
- Coordinates are decimal degrees. Elevations and landing-surface dimensions are in feet. The scheduled-service flag describes the facility. A scenario still needs its own flight timetable, airport capacity, closure window, gate assumptions and turnaround rules.

| Fixture code | OurAirports `id` | `ident` | Airport | Landing-surface rows |
| --- | ---: | --- | --- | ---: |
| JNB | 31055 | FAOR | O.R. Tambo International Airport | 2 |
| CPT | 2775 | FACT | Cape Town International Airport | 2 |
| NBO | 3206 | HKJK | Jomo Kenyatta International Airport | 1 |
| DXB | 5235 | OMDB | Dubai International Airport | 2 |
| LHR | 2434 | EGLL | London Heathrow Airport | 2 |

The existing [JNB fixture](../../fixtures/jnb.json) uses a single simulated arrival runway. Use the catalogue records to design the next two-runway fixture, then write down its expected queue and arrival order before adding capacity rules.

## Read and verify the snapshot

From this directory, run `xz -dk airports.csv.xz` to extract the curated airport table, or use Python's standard library to read rows directly. The following verifies each decompressed file listed in [SHA256SUMS](SHA256SUMS) and checks the JNB lookup without printing a row.

```sh
python3 - <<'PY'
import csv
import hashlib
import lzma
from pathlib import Path

for line in Path('SHA256SUMS').read_text().splitlines():
    expected, name = line.split()
    with lzma.open(name + '.xz', 'rb') as file:
        actual = hashlib.sha256(file.read()).hexdigest()
    if actual != expected:
        raise SystemExit(f'Checksum mismatch for {name}')

with lzma.open('airports.csv.xz', 'rt', encoding='utf-8', newline='') as file:
    jnb = next((airport for airport in csv.DictReader(file) if airport['iata_code'] == 'JNB'), None)
if jnb is None:
    raise SystemExit('JNB lookup failed')
print('JNB lookup passed')
PY
```

When updating the catalogue, pin all four source files to one upstream commit and verify each download against its upstream Git blob before curating. Record the source commit and hashes, the curated airport hash, row counts and any unresolved joins. Keep the unmodified airport source at its canonical upstream URL rather than storing a raw copy in this repository. This snapshot had no unresolved airport-to-country, airport-to-region or runway-to-airport references.
