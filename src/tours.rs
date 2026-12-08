use crate::app::{App, Screen};
use anyhow::{Context, Result, ensure};

type Stop = (&'static str, &'static str);
const TOURS: &[(&str, &[Stop])] = &[
    (
        "The world of Archimedes",
        &[
            ("article 0", "Read the biography"),
            ("math", "Change polygon order and compare the bounds on π"),
            (
                "mechanics lever",
                "Move the load arm and inspect the moment",
            ),
            ("mechanics buoyancy", "Compare density and displaced volume"),
            ("mechanics screw", "Change lift and flow parameters"),
            ("visualize screw", "Rotate the screw assembly"),
        ],
    ),
    (
        "From Earth to the stars",
        &[
            ("article 124", "Inspect the geometry of a Kepler ellipse"),
            ("astronomy solar", "Inspect the historical TDB epoch"),
            ("astronomy planetarium", "Inspect a catalog star"),
            ("astronomy orbits", "Change eccentricity"),
            ("astronomy missions", "Compare transfer burns"),
            ("astronomy relativity", "Change the dimensionless speed"),
        ],
    ),
    (
        "From sand to silicon",
        &[
            (
                "matter elements Si",
                "Inspect silicon and its standard atomic weight",
            ),
            ("matter crystals silicon", "Inspect the unit cell"),
            ("matter materials", "Read the directional modulus"),
            ("article 140", "Read about the insulated gate"),
            ("electrical semiconductor", "Inspect switching behavior"),
            ("electrical logic", "Step the logic network"),
            (
                "electrical cpu sum",
                "Step or run the assembled sum program",
            ),
        ],
    ),
    (
        "The quantum world",
        &[
            ("matter orbitals 2pz", "Inspect the nodal plane"),
            ("quantum slits", "Compare coherent paths"),
            ("quantum bloch", "Inspect a single-qubit state"),
            (
                "quantum bell",
                "Execute the circuit and sample the outcomes",
            ),
            (
                "quantum grover",
                "Follow the amplitudes through the search circuit",
            ),
            ("quantum crypto", "Select a cryptographic experiment"),
        ],
    ),
    (
        "The architecture of matter",
        &[
            ("matter elements", "Select an element"),
            (
                "matter molecules HOH",
                "Measure the H–O–H angle with :matter measure 2 1 3",
            ),
            ("matter crystals silicon", "Inspect a periodic structure"),
            ("matter spectra", "Select a Balmer transition"),
            ("matter nuclear", "Compare survivors with exponential decay"),
            ("matter particles", "Inspect the Standard Model register"),
            (
                "matter collisions 2",
                "Compare the reconstructed mass with the source row",
            ),
        ],
    ),
    (
        "The engineer’s workbench",
        &[
            ("article 114", "Read the assumptions behind beam deflection"),
            ("mechanics beam", "Compare displacement and bending moment"),
            (
                "cad",
                "Open a drawing with :example 03 and measure the profile",
            ),
            ("visualize lever", "Rotate the engineering model"),
            (
                "matter materials",
                "Use :matter beam to transfer the material and :capture TITLE to save",
            ),
            (
                "notes",
                "Inspect an entry and export it with :export-note ID NEW.json",
            ),
        ],
    ),
];
pub fn command(a: &mut App, name: &str, arg: &str) -> Result<bool> {
    if name == "tours" || arg.is_empty() {
        a.screen = Screen::Notes;
        a.playing = false;
        a.research.scroll = 0;
        a.research.doc = format!(
            "SCIENTIFIC DISCOVERY TOURS\n\n{}\n\n:tour NUMBER   :tour next   :tour resume   :tour previous",
            TOURS
                .iter()
                .enumerate()
                .map(|(i, (name, _))| format!("{:02}   {name}", i + 1))
                .collect::<Vec<_>>()
                .join("\n")
        );
        return Ok(true);
    }
    let (id, step) = match arg {
        "resume" | "next" | "previous" => {
            let raw: String = a
                .store
                .db
                .query_row(
                    "SELECT value FROM workstation_state WHERE key='tour'",
                    [],
                    |r| r.get(0),
                )
                .context("Start a tour with :tour NUMBER")?;
            let (id, n): (usize, usize) = serde_json::from_str(&raw)?;
            (
                id,
                match arg {
                    "next" => n.saturating_add(1),
                    "previous" => n.saturating_sub(1),
                    _ => n,
                },
            )
        }
        n => (
            n.parse::<usize>()?
                .checked_sub(1)
                .context("Tour numbers begin at 1")?,
            0,
        ),
    };
    let (title, stops) = TOURS.get(id).context("Choose tour 1–6")?;
    ensure!(
        step < stops.len(),
        "Tour complete. Choose another in :tours or use :tour previous."
    );
    let (cmd, hint) = stops[step];
    a.command(cmd)?;
    a.store.db.execute(
        "INSERT OR REPLACE INTO workstation_state VALUES ('tour',?1)",
        [serde_json::to_string(&(id, step))?],
    )?;
    a.message = format!(
        "{title}  {}/{}  ·  {hint}  ·  :tour next",
        step + 1,
        stops.len()
    );
    Ok(true)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tours_open_registered_workspaces() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut app = App::new(
            crate::storage::Store::at(root.path(), root.path())?,
            vec![],
            "text".into(),
        );
        for (id, (_, stops)) in TOURS.iter().enumerate() {
            app.command(&format!("tour {}", id + 1))?;
            for _ in 1..stops.len() {
                app.command("tour next")?;
            }
            app.command("directory")?;
            app.command("tour resume")?;
        }
        Ok(())
    }
}
