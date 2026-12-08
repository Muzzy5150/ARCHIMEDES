# Installing and inspecting astronomical data

The executable carries one fully offline edition. Open the solar register with `archimedes astronomy solar`, inspect the source and coverage with `archimedes astronomy datasets`, or request a six-component state with `archimedes astronomy state Earth 2461380.0`. Numeric inputs are Julian dates on the TDB scale. A civil input such as `2026-12-05T12:00:00Z` first goes through the documented clock conversion. The two inputs correspond to different physical instants.

## Bundled edition

| Asset | Bytes | Contents |
|---|---:|---|
| vectors.bin | 643,680 | Hourly position and velocity at 745 epochs for each of 18 bodies |
| ephemeris.json | 9,776 | Version, source request per body, solution identification, grid and digest |
| physical.json | 6,125 | NAIF gravitational parameters, ellipsoid radii and secular rotation coefficients |
| bright-stars.json | 74,637 | 1,625 Hipparcos objects with magnitudes, names, coordinates and constellation membership |
| earth.jpg | 38,222 | Downsampled 512 × 256 NASA Earth Observatory July 2004 composite |
| earthrise.jpg | 105,935 | Apollo 11 mission photograph AS11-44-6550 |

The first sample is **2461375.5 JD TDB** (1 December 2026). The last is **2461406.5 JD TDB** (1 January 2027). Both endpoints are valid. Geometric states use the solar-system barycenter as origin, ICRF equatorial axes and kilometres and kilometres per second. Positions between samples use cubic Hermite interpolation and velocities use its time derivative. An out-of-coverage query fails. The digest of the vector bytes is `458b7ddcda9aee3b770795983f95b7ab74ef958da276be1793b6daab59c32791`. The bundled manifest preserves the retrieval timestamp and original Horizons request for each target. [Bundle manifest](../assets/astronomy/ephemeris.json) · [JPL Horizons manual](https://ssd.jpl.nasa.gov/horizons/manual.html)

## Optional local editions

Run the following from the checkout with Python 3.11 or later. Only the first command contacts JPL. Choose a new directory and a previously unused installation name.

```sh
python3 scripts/astronomy_data.py horizons july-vectors --start 2025-07-01 --end 2025-07-02 --hours 6
archimedes astronomy install-dataset july july-vectors
archimedes astronomy coverage july
archimedes astronomy dataset-state july Earth 2025-07-01T12:00:00Z
```

The acquisition tool makes sequential requests, checks conventions and sample epochs, and writes the edition after receiving all 18 tables. A separate operator may transfer those two files to an offline machine and run the install step there. Installation checks the dimensions, version, expected target identities, finite values, coordinate conventions, declared coverage and SHA-256. The digest detects corruption. Source authenticity depends on the origin of the package. The workstation stores the validated edition atomically under the platform’s application-data directory in `ephemerides/NAME.arcvec`. Names accept ASCII letters, digits and hyphens up to 48 characters. Installing a new edition never extends the bundled visual atlas. Query additional editions by installation name. [Horizons API specification](https://ssd-api.jpl.nasa.gov/doc/horizons.html)

Version 1 stores six little-endian binary64 values per body and epoch, grouped by target in manifest order. The reader accepts 2–8,192 uniformly spaced samples per body, steps from 1 to 86,400 seconds, up to 64 KiB of manifest and 8 MiB of vectors. Earlier epochs in an installed table can be queried directly in JD TDB. The civil conversion is limited to its documented leap-second interval. The acquisition helper accepts evenly divisible daily grids at 1, 2, 3, 6, 12 or 24 hours.

## Provenance and reader choice

JPL planetary SPK files and the NAIF toolkit support wider intervals and more frames. This release uses sampled tables so installation size, accepted conventions and interpolation cost stay explicit. An independent test used Python jplephem with a DE440s kernel. That reader and kernel are QA tools. Runtime requires neither Python nor a network connection. [JPL ephemeris distribution](https://ssd.jpl.nasa.gov/planets/eph_export.html) · [NAIF SPICE](https://naif.jpl.nasa.gov/) · [Reference measurements](ASTRONOMY_ACCEPTANCE.md)

The star subset adapts David Nash’s HYG v4.1. It retains entries with a Hipparcos identifier and visual magnitude ≤ 5, converts right ascension to degrees, selects columns and sorts by magnitude. The adapted data is distributed under CC BY-SA 4.0. The asset register records separate credits, permitted use, processing and hashes for the NASA imagery and numerical data. [HYG pinned edition](https://github.com/astronexus/HYG-Database/tree/c7f7f883fe678cc7680169a50ccd7dcc49b060ce/hyg/CURRENT) · [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) · [Asset register](../assets/manifest.json)
