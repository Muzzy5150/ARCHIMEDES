# Research register

## Circuits, devices and computing

The native experiments use Kirchhoff current and voltage laws, ideal component constitutive relations and first-order energy storage. The ngspice 47 manual informed the explicit interchange subset, and the independent executable supplied reference voltages and phasors. [Kirchhoff’s rules](https://openstax.org/books/university-physics-volume-2/pages/10-3-kirchhoffs-rules) · [RC charging](https://openstax.org/books/university-physics-volume-2/pages/10-5-rc-circuits) · [RLC resonance](https://openstax.org/books/university-physics-volume-2/pages/15-5-resonance-in-an-ac-circuit) · [ngspice manuals](https://ngspice.sourceforge.io/docs.html)

The MOS history dossier follows the Computer History Museum milestone and its references. The diagram illustrates an enhancement-mode n-channel device and is original to ARCHIMEDES. The switching experiment uses an explicitly simplified threshold model. The computer architecture dossier distinguishes historical machines from the original ARC16 design. The reversible-logic dossier links to the existing quantum simulator. [MOS history](https://www.computerhistory.org/siliconengine/metal-oxide-semiconductor-mos-transistor-demonstrated/) · [MIT 6.012, MOSFET cross-sections](https://ocw.mit.edu/courses/6-012-microelectronic-devices-and-circuits-spring-2009/resources/mit6_012s09_lec08/) · [Grover’s 1996 paper](https://arxiv.org/abs/quant-ph/9605043)

## Celestial mechanics and space exploration

The December 2026 planetary states come from geometric Horizons vector requests. Physical constants use NAIF planetary constants and mass parameters. The observing chart uses David Nash’s HYG v4.1 and distinguishes the underlying catalogue from the calculated local horizon. [Source requests and independent checks](ASTRONOMY_DATA.md) · [NAIF planetary constants](https://naif.jpl.nasa.gov/pub/naif/generic_kernels/pck/) · [USNO sidereal time](https://aa.usno.navy.mil/faq/GAST)

The mission collection distinguishes the Apollo photograph, the Voyager encounters, Cassini observations of Enceladus and New Horizons’ Pluto encounter from the idealized transfers in the laboratory. The offline dossier bibliography includes dated events and individual references. [Apollo image archive](https://www.nasa.gov/wp-content/uploads/static/history/ap11ann/kippsphotos/apollo.html) · [Voyager](https://science.nasa.gov/mission/voyager/) · [Cassini at Enceladus](https://science.nasa.gov/mission/cassini/science/enceladus/) · [New Horizons](https://science.nasa.gov/mission/new-horizons/)

## The CAD reference

Independent reference checkout examined at revision **297843661a78f6941f4f296a73f558f47da1c94b**. The snapshot contains 969 reachable commits and 28 author-name entries in `git shortlog -sn HEAD`. Names can be aliases. The earliest reachable commits, dated 2 January 2008, describe building an SVN tree. They establish a boundary of this history. The project’s founding date remains unresolved. The last commit, 27 February 2013, updates the README. [Revision](https://github.com/ArchimedesCAD/Archimedes/tree/297843661a78f6941f4f296a73f558f47da1c94b)

| Record | Observation |
|---|---|
| Contributor evidence | The core manifest names Hugo Corbucci as bundle vendor. Git records 179 commits under hugo.corbucci, 161 under nitao and 129 under lreal. Other recorded names include keizo, rsider, ttogores, fsokol and Calebe de Paula Bianchini. Counts describe reachable commits per recorded author name. |
| Product | The README describes Java SE 1.5, Eclipse RCP development setup, plugin imports, and launching archimedes.product from br.org.archimedes.core. |
| Runtime | The core bundle manifest declares version 0.64.0, Eclipse runtime and UI dependencies, OpenGL and Batik. The source tree contains renderer fragments for macOS, Linux and Windows. |
| Contributions | core/plugin.xml defines factory, importer, exporter, nativeFormat, element, intersections, trims, extends and fillets extension points. line/plugin.xml binds the Line model and LineFactory, shortcut and menu contributions. |
| Tools | Separate bundles cover arcs, circles, ellipses, semilines, infinite lines, polylines, dimensions, snap, orthogonal input, fillet and transformations. Numerous tools have sibling test bundles. |
| Persistence | io.xml.tests/emptyDrawing.arc holds XML with viewport, zoom and layer styling. Other bundles target DXF, PDF and SVG. A June 2011 commit message records XML ellipse import/export work. |
| Build history | June 2012 commits discuss Travis and build/test coupling. These are development records rather than release dates. |
| Rights | core/LICENSE.TXT identifies EPL 1.0. Rights of unrelated media or bundled software need individual review before reuse. |

[Original developer README](https://github.com/ArchimedesCAD/Archimedes/blob/297843661a78f6941f4f296a73f558f47da1c94b/README) · [Core manifest](https://github.com/ArchimedesCAD/Archimedes/blob/297843661a78f6941f4f296a73f558f47da1c94b/br.org.archimedes.core/META-INF/MANIFEST.MF) · [Line contributions](https://github.com/ArchimedesCAD/Archimedes/blob/297843661a78f6941f4f296a73f558f47da1c94b/br.org.archimedes.line/plugin.xml) · [XML fixture](https://github.com/ArchimedesCAD/Archimedes/blob/297843661a78f6941f4f296a73f558f47da1c94b/br.org.archimedes.io.xml.tests/emptyDrawing.arc) · [Core license](https://github.com/ArchimedesCAD/Archimedes/blob/297843661a78f6941f4f296a73f558f47da1c94b/br.org.archimedes.core/LICENSE.TXT)

## Exhibit evidence

- **Syracuse and Alexandria.** MacTutor discusses the evidence from the surviving works and the lost ancient biography. Geographic and chronological claims use the reference’s approximate dates. The portraits are later depictions. [University of St Andrews](https://mathshistory.st-andrews.ac.uk/Biographies/Archimedes/)
- **The manuscript.** The Palimpsest Project documents the codex, underlying mathematical texts, imaging and conservation. The reading screen is an original editorial summary. [Project overview](https://archimedespalimpsest.org/about/)
- **The polygons.** Proposition 3 in Measurement of a Circle supplies the historical comparison. The program evaluates modern floating-point sine and tangent. It illustrates the argument and does not independently compute π from first principles. [Heath, The Works of Archimedes](https://archive.org/details/worksofarchimede00arch)


## Scientific collection

The archive records sources and publication dates with each exhibit. Demonstrations have their own provenance. Graph captions identify conceptual and mathematical connections.

- **Entanglement and Bell correlations.** Bell, On the Einstein Podolsky Rosen paradox (1964), Physics 1, 195. Nobel Prize in Physics, scientific background (4 October 2022). [Source record](https://www.nobelprize.org/prizes/physics/2022/press-release/)
- **From radiation quanta to wave mechanics.** Planck (1900), Einstein (1905), Bohr (1913), Heisenberg (1925), Schrödinger (1926). Historical survey: Heriot-Watt University, A brief history of quantum mechanics. [Source record](https://www.macs.hw.ac.uk/~bernd/F14ZD1/qcnotes.pdf)
- **A computer for amplitudes.** Feynman, Simulating Physics with Computers (1982); Deutsch (1985); Shor, FOCS (1994); Grover, STOC (1996). [Source record](https://doi.org/10.1007/BF02650179)
- **Choosing a physical qubit.** Cirac & Zoller, Physical Review Letters 74 (1995), 4091; Shor, Physical Review A 52 (1995), R2493; NIST Ion Traps research overview. [Source record](https://www.nist.gov/programs-projects/ion-traps)
- **Secrets, signatures and noisy lattices.** NIST FIPS 203 and FIPS 204, both published 13 August 2024; Shannon, A Mathematical Theory of Communication (1948). [Source record](https://www.nist.gov/news-events/news/2024/08/nist-releases-first-3-finalized-post-quantum-encryption-standards)
- **A machine, a program and a model.** Turing, On Computable Numbers (1936–37); Computer History Museum, The Babbage Engine; Bardeen and Brattain, Physical Review (1948). [Source record](https://www.computerhistory.org/babbage/)
- **Voyager and the cost of distance.** NASA Voyager mission history and science record, launches (1977), heliopause crossings (2012 and 2018). [Source record](https://science.nasa.gov/mission/voyager/)
- **Holding a plasma away from a wall.** ITER, What is a tokamak?; J. D. Lawson, Some Criteria for a Power Producing Thermonuclear Reactor (1957). [Source record](https://www.iter.org/machine/what-tokamak)
- **Control near a singular configuration.** K. Lynch and F. Park, Modern Robotics, Cambridge University Press (2017), chapter 5. [Source record](https://modernrobotics.northwestern.edu/nu-gm-book-resource/velocity-kinematics-and-statics/)
- **From a vector boundary to a manufactured part.** Richard Courant, Variational Methods for the Solution of Problems of Equilibrium and Vibrations (1943), Bulletin of the AMS 49, 1–23. [Source record](https://doi.org/10.1090/S0002-9904-1943-07818-4)
- **Light, clocks and curved spacetime.** Einstein, On the Electrodynamics of Moving Bodies (1905) and The Foundation of the General Theory of Relativity (1916); manuscript facsimile credited in the asset register. [Source record](https://doi.org/10.1002/andp.19163540702)

## Mechanical science

- **Balancing loads about a fulcrum.** T. L. Heath, The Works of Archimedes (1897), On the Equilibrium of Planes; OpenStax, Physics (2020), §9.3; Chambers, Cyclopaedia (1728). [Source record](https://openstax.org/books/physics/pages/9-3-simple-machines)
- **From pitch circles to a gear train.** Kohara Gear Industry, Calculation of Gear Dimensions, §4.1 (consulted 2026-12-05); Chambers, Cyclopaedia (1728), vol. 2, plate 11. [Source record](https://khkgears.net/new/gear_knowledge/gear_technical_reference/calculation_gear_dimensions.html)
- **Lifting water and balancing pressure.** Science History Institute, An Archimedean Screw, printed 1529; OpenStax, University Physics Volume 1 (2016), §§14.3–14.4. [Source record](https://digital.sciencehistory.org/works/47429987k)
- **Reading a beam through three diagrams.** Air Force Flight Dynamics Laboratory, Stress Analysis Manual (1986), Simple Beam Bending; Chambers, Cyclopaedia (1728), contextual plate of mechanical powers. [Source record](https://engineeringlibrary.org/reference/simple-beam-bending-air-force-stress-manual)
- **Closing the loop in a moving linkage.** Kevin Lynch and Frank Park, Modern Robotics (Cambridge University Press, 2017), chapters 6 and 7, analytical kinematics. Historical plate from Chambers (1728). [Source record](https://modernrobotics.northwestern.edu/nu-gm-book-resource/kinematics-of-closed-chains/)
- **Commanded motion and feedback.** Smithsonian Institution, Feedback Mechanisms, chapter 2, Steam Engine Governors; Lynch and Park, Modern Robotics (2017), chapter 6. NASA, Canadarm2 photograph (2022). [Source record](https://modernrobotics.northwestern.edu/nu-gm-book-resource/inverse-kinematics-of-open-chains/)
- **Reading a machine in a woodcut.** Science History Institute, An Archimedean Screw, in Vier Bücher der Ritterschafft, printed by Heinrich Stayner (1529). [Source record](https://digital.sciencehistory.org/works/47429987k)

## Quantum hardware and measurement

- **From a transmon to a classical bit.** Koch et al., Physical Review A 76, 042319 (2007). Blais et al., Reviews of Modern Physics 93, 025005 (2021). [Source record](https://doi.org/10.1103/RevModPhys.93.025005)
- **Fabrication, connectivity and compilation.** Krantz et al., A quantum engineer’s guide to superconducting qubits, Applied Physics Reviews 6, 021318 (2019). IBM Quantum Compute, backend targets and ISA circuits, consulted 2026-12-05. [Source record](https://doi.org/10.1063/1.5089550)
- **Relaxation, dephasing and incomplete knowledge.** James et al., Measurement of qubits, Physical Review A 64, 052312 (2001). Krantz et al., Applied Physics Reviews 6, 021318 (2019). [Source record](https://doi.org/10.1103/PhysRevA.64.052312)
- **A syndrome is information about an error.** Google Quantum AI, Suppressing quantum errors by scaling a surface code logical qubit, Nature 614, 676–681 (2023). [Source record](https://doi.org/10.1038/s41586-022-05434-1)
- **What a pair of measurements can certify.** Gühne and Tóth, Entanglement detection, Physics Reports 474, 1–75 (2009). Hoeffding, Journal of the American Statistical Association 58, 13–30 (1963). [Source record](https://doi.org/10.1016/j.physrep.2009.02.004)

## Scientific visualization

- Colette Hemingway, *Architecture in Ancient Greece* (Metropolitan Museum of Art, 2003). The procedural column and temple illustrate component order and the load path. Their dimensions are educational choices. [Museum essay](https://www.metmuseum.org/essays/architecture-in-ancient-greece)
- JPL Solar System Dynamics gives the eccentric-anomaly equation and the transformation from orbital-plane coordinates. The orbit exhibit uses normalized units and idealized elements. [Keplerian equations](https://ssd.jpl.nasa.gov/planets/approx_pos.html)
- The quantum state view uses the project's independently checked Rust simulator. The oscillator uses a separable two-dimensional ground state. The hydrogen example takes the real 2pₓ orbital in the z = 0 plane and displays its squared modulus. [IBM quantum information](https://quantum.cloud.ibm.com/learning/en/courses/basics-of-quantum-information/single-systems/quantum-information) · [OpenStax oscillator](https://openstax.org/books/university-physics-volume-3/pages/7-6-the-quantum-harmonic-oscillator) · [OpenStax hydrogen atom](https://openstax.org/books/university-physics-volume-3/pages/8-1-the-hydrogen-atom)
- The depth rasterizer is original Rust code. The distinction between linearly interpolating distance and interpolating reciprocal distance in perspective follows standard rasterization geometry. [Depth interpolation reference](https://www.scratchapixel.com/lessons/3d-basic-rendering/rasterization-practical-implementation/visibility-problem-depth-buffer-depth-interpolation.html)

## Matter and atomic science

New dossiers connect Curie’s ionization measurements, Bohr and wave mechanics, Hodgkin’s structure determinations and CMS reconstruction to working experiments. Publication and asset credits appear in the dossiers and data inventory. [Matter sources](MATTER_SOURCES.md)
