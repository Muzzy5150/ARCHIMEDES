# Collection rights

## Electronics collection

The n-channel MOS cross-section is a new MIT-licensed teaching diagram drawn by the project. Material colours identify regions and the vertical dimensions are exaggerated. The generator is included. The historical computer dossier reuses the previously credited ENIAC photograph. The circuit, scope, digital timing and processor images in the acceptance report are captures of the running workstation. [MOS diagram](../assets/electrical/mos-section.png) · [Generator](../scripts/electrical_plate.py) · [Digests and credits](../assets/manifest.json)

## Observatory collection

David Nash’s HYG v4.1 bright-star subset retains its CC BY-SA 4.0 terms. The NASA Blue Marble Earth map is a reduced July 2004 composite credited to Reto Stöckli and the NASA Earth Observatory. AS11-44-6550 is a historical Apollo 11 mission photograph. The JPL vectors and NAIF constants carry their own origin, processing and scientific credits. Original screenshot captures show how the workstation presents these materials. Per-file rights and SHA-256 identifiers appear in the manifest. [Asset register](../assets/manifest.json) · [Dataset credits](ASTRONOMY_DATA.md) · [NASA Blue Marble](https://science.nasa.gov/earth/earth-observatory/blue-marble-next-generation/base-map/)

| Plate | Attribution and status |
|---|---|
| Portrait of a scholar (Archimedes?) | Domenico Fetti, c. 1620, oil on canvas, Gemäldegalerie Alte Meister, Dresden. Public-domain reproduction of a historical painting. Identification of the sitter remains uncertain. [File record](https://commons.wikimedia.org/wiki/File:Domenico-Fetti_Archimedes_1620.jpg) |
| Ideal portrait | Creator and artwork date unknown. The Commons record gives December 2004 as a file date and marks the image public domain. A later imagined likeness. [File record](https://commons.wikimedia.org/wiki/File:Archimedes_(Idealportrait).jpg) |

The two portrait JPEGs are embedded in the executable. The manifest records each repository path, credit, source, rights, digest and historical status. Both works are human-made historical depictions. The label “reconstructed” is reserved for new reconstructions created for this project. Geometry diagrams are calculated at runtime.

Before adding an image, inspect its individual rights statement, retain attribution, identify its origin and historical status, bound its decoded dimensions, then record the hash of the distributed file. Store source URLs for provenance. Runtime display always uses local bytes.

## Scientific plates

The distributed files are local JPEG derivatives. Their digests cover the included bytes.

| Plate | Creator and date | Rights and record |
|---|---|---|
| einstein | Ferdinand Schmutzer; restoration by Adam Cuerden, 1921 | Public domain; see individual Commons file record. [Source and credit](https://commons.wikimedia.org/wiki/File:Einstein_1921_by_F_Schmutzer_-_restoration.jpg) |
| manuscript | Albert Einstein, 1915–1916 | Public domain; see individual Commons file record. [Source and credit](https://commons.wikimedia.org/wiki/File:GeneralRelativityTheoryManuscript.jpg) |
| voyager | NASA / JPL, 1977 spacecraft photograph | Public domain (US government work). [Source and credit](https://commons.wikimedia.org/wiki/File:Voyager.jpg) |
| robot | NASA, 16 February 2022 | Public domain (US government work). [Source and credit](https://commons.wikimedia.org/wiki/File:ISS-66_The_International_Space_Station%27s_Canadarm2_robotic_arm.jpg) |
| eniac | U.S. Army, 1940s | Public domain (US government work). [Source and credit](https://commons.wikimedia.org/wiki/File:Eniac.jpg) |
| trap | Y. Colombe / NIST, 23 February 2011 | Public domain (US government work). [Source and credit](https://commons.wikimedia.org/wiki/File:Quantum_Computing%3B_Ion_Trapping_%285941055642%29.jpg) |
| tokamak | U.S. Department of Energy, TFTR era; photo published June 2014 | Public domain (US government work). [Source and credit](https://commons.wikimedia.org/wiki/File:U.S._Department_of_Energy_-_Science_-_114_036_002_%2814281232250%29.jpg) |

## Engineering reconstructions

Plates 01–10 are original MIT-licensed technical drawings by ARCHIMEDES contributors. Dimensions and outlines are educational reconstructions. Each PNG is rendered from its corresponding native document. The manifest identifies its source file, creator, date, rights and SHA-256. [Editable originals](../examples/cad) · [Preview files](../assets/engineering) · [Manifest](../assets/manifest.json)

## Engineering history plates

- **Table of Mechanicks**, Chambers’s *Cyclopaedia*, volume 2, plate 11 (1728). Engraver unidentified. The bundled JPEG is a resized public-domain scan. [Collection record](https://commons.wikimedia.org/wiki/File:Table_of_Mechanicks,_Cyclopaedia,_Volume_2.jpg)
- **An Archimedean Screw**, woodcut in *Vier Bücher der Ritterschafft*, printed by Heinrich Stayner in Augsburg (1529). Artist unidentified. Courtesy of the Science History Institute, Roy G. Neville Historical Chemical Library. Public Domain Mark 1.0. [Collection record](https://digital.sciencehistory.org/works/47429987k)

Run-time assembly drawings are original parameterized teaching diagrams. Captures of the running application are identified by platform in the acceptance report. The manifest records the digests of the historical images and the ten original engineering previews.

## Quantum science plates

The cryogenic readout schematic, transverse-coherence plot and parity-extraction circuit are original MIT-licensed illustrations generated from [the drawing source](../tools/quantum_plates.py). The manifest records their SHA-256 digests. These plates illustrate analytical models and circuits. [Asset register](../assets/manifest.json)

## Scientific model collection

The assembly and surface generators are original MIT-licensed project code. The gear rim reuses the project's editable educational profile. The independent OBJ fixture was generated locally using trimesh 5.2.2 with `creation.icosphere(subdivisions=1, radius=1)`, then exported without normals or colors. Its SHA-256 is checked by the application doctor. The original macOS screenshots and recording show the running software. [OBJ fixture](../examples/meshes/icosphere.obj) · [Asset manifest](../assets/manifest.json)

## Matter additions

The original Bain News Service photograph carries the Library of Congress item-specific rights advisory. The scientific datasets have their own redistribution records. [Bain photograph](https://www.loc.gov/pictures/item/2014712813/) · [Scientific inventory](MATTER_SOURCES.md)

## Workstation review archive

The data register covers 54 scientific and image items. The engineering plates and QASM source examples have separate original-source identifiers. Scientific references, source credits and third-party license texts travel with the review archive. Software screenshots in the repository were captured from the active terminal. Artwork and scientific data visible inside those screenshots retain their individual conditions. [Data rights](../content/rights.json) · [Example rights](../content/example-rights.json) · [Individual Commons record checks](measurements/commons-rights.json)

The current package distributes an attributed adaptation of Materials Project mp-149 under CC BY 4.0. The previous 9008565 CIF came from AMCSD 0011243, citing R. W. G. Wyckoff (1963), and has an item-specific scientific-community permission notice. COD gives a general CC0 dedication, and the RRUFF FAQ distinguishes data from external contributors. Those statements did not settle unrestricted permission for this exact CIF. Only its historical identifiers and provenance survive in the new executable. The NIST multi-element SRD collection remains operator-supplied. [Materials Project](https://materialsproject.org/materials/mp-149) · [License](https://creativecommons.org/licenses/by/4.0/) · [COD](https://cod.psdi.ac.uk/) · [RRUFF FAQ](https://www.rruff.net/help/faq/) · [Original record](https://www.crystallography.net/cod/9008565.html)
