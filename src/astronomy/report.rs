use super::{data::*, physics::*, station::Session};
use anyhow::Result;
use serde_json::{Value, json};
pub fn record(s: &Session) -> Result<Value> {
    s.validate()?;
    let jd = s.jd_tdb;
    let target = s.body;
    let outputs = match s.topic.as_str() {
        "planetarium" => {
            let star = &STARS[s.star];
            let angles = s.site.map(|[lat, lon]| {
                let (a, b) = horizontal(star.3, star.4, lat, lon, jd);
                json!({"az_deg":a.to_degrees(),"alt_deg":b.to_degrees()})
            });
            json!({"hip":star.0,"name":star.1,"constellation":star.2,"ra_deg_j2000":star.3,"dec_deg_j2000":star.4,"v_mag":star.5,"horizontal":angles})
        }
        "gravity" => {
            let g = s.gravity()?;
            json!({"states_barycentric":g.bodies,"elapsed_s":s.steps as f64*s.dt,"relative_energy_drift":g.energy,"relative_angular_momentum_drift":g.angular,"linear_momentum_drift_per_mass_km_s":g.momentum,"trails_km":g.trails})
        }
        "orbits" => {
            let el = &s.elements;
            let state = el.state(el.anomaly.to_radians());
            let (h, e, energy) = invariants(state, EARTH);
            json!({"state_geocentric":state,"specific_energy_km2_s2":energy,"angular_momentum_km2_s":h,"eccentricity_vector":e,"period_days":period_days(el),"escape_km_s":(2.*EARTH/state.position_km.norm()).sqrt(),"apoapsis_km":(el.e<1.).then(||el.periapsis_km*(1.+el.e)/(1.-el.e))})
        }
        "missions" => serde_json::to_value(s.plan.run(s.r1, s.r2, s.mass, s.isp)?)?,
        "deep-space" => {
            json!({"temperature_K":s.temperature,"peak_nm":2.897771955e6/s.temperature,"spectral_radiance_W_m3_sr": blackbody(500.,s.temperature),"sample_wavelength_nm":500.})
        }
        "transit" | "redshift" => s.phenomena.output(&s.topic),
        "relativity" => {
            json!({"beta":s.beta,"collinear_velocity_sum_over_c":(s.beta+s.phenomena.second_beta)/(1.+s.beta*s.phenomena.second_beta),"lorentz_factor":gamma(s.beta)?,"proper_time_per_coordinate_time":1./gamma(s.beta)?,"length_ratio":1./gamma(s.beta)?})
        }
        _ => {
            let state = query(target, jd)?;
            let sun = query(0, jd)?;
            json!({"name":NAMES[target],"naif_id":META["bodies"][target]["id"],"volume_equivalent_radius_km":mean_radius(target),"constants":PHYSICAL[target],"mass_kg_derived":PHYSICAL[target].gm_km3_s2*1e9/6.67430e-11,"signed_rotation_days":360./PHYSICAL[target].meridian[1],"icrf_ssb":state,"heliocentric_distance_au":(state.position_km-sun.position_km).norm()/AU})
        }
    };
    Ok(
        json!({"edition":1,"classification":s.mode(),"utc":utc_text(jd),"jd_tdb":jd,"jd_tt":jd-periodic_tt_offset(jd)/DAY,"jd_utc":utc_jd(jd),"observer_degrees":s.site,"parameters":s,"outputs":outputs,"dataset_sha256":META["sha256"],"catalog":"HYG v4.1, V ≤ 5","readouts":s.inspect()?}),
    )
}
/// Tall form CSV preserves the units in field names and indices in vector paths.
pub fn csv(v: &Value) -> String {
    fn cells(path: &str, v: &Value, out: &mut String) {
        match v {
            Value::Object(m) => {
                for (k, x) in m {
                    cells(&format!("{path}/{k}"), x, out)
                }
            }
            Value::Array(a) => {
                for (i, x) in a.iter().enumerate() {
                    cells(&format!("{path}/{i}"), x, out)
                }
            }
            _ => {
                let value = v
                    .as_str()
                    .map(|text| {
                        if text.trim_start().starts_with(['=', '+', '-', '@'])
                            || text.starts_with(['\t', '\r', '\n'])
                        {
                            format!("'{text}")
                        } else {
                            text.to_owned()
                        }
                    })
                    .unwrap_or_else(|| v.to_string());
                out.push_str(&format!(
                    "\"{}\",\"{}\"\n",
                    path.replace('"', "\"\""),
                    value.replace('"', "\"\"")
                ));
            }
        }
    }
    let mut out = String::from("field,value\n");
    cells("", v, &mut out);
    out
}

#[cfg(test)]
mod csv_tests {
    #[test]
    fn spreadsheet_text_and_numeric_cells() {
        let output = super::csv(&serde_json::json!({"label":"=reference", "energy":-3.5}));
        assert!(output.contains("'=reference"));
        assert!(output.contains("\"-3.5\""));
    }
}
