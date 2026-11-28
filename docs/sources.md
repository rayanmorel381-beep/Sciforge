<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# Sources de comparaison / Comparison sources

Pour croiser deux valeurs, identifiez d’abord la grandeur, l’unité, les entrées et les conditions de mesure. L’index ci-dessous regroupe les URL externes déclarées dans les manifestes du catalogue local. Chaque lien de collection mène au manifeste qui cite la source. Un manifeste peut citer une mesure, un exemple pédagogique ou une table de paramètres. Le [rapport](../reports/review.json) précise le contrôle réellement effectué et peut citer des preuves complémentaires pour un écart particulier.

To cross-check two values, match quantity, units, inputs and measurement conditions first. This index groups the external URLs declared in the local catalogue’s collection manifests. Each collection link opens the citing manifest. A citation may identify a measurement, a worked example or a parameter table. The review specifies what was actually checked and can cite additional evidence for individual discrepancies.

| Registre / Registry | Usage |
|---|---|
| [local.json](../src/contracts/local.json) | Empreintes de fichiers de référence disponibles hors ligne / Digests of local reference files. |
| [upstream.json](../references/upstream.json) | Clés et URL pour l’import d’instantanés et la surveillance amont / Keys and URLs for snapshot import and upstream monitoring. |
| [public-records.json](../references/public-records.json) | Définition des collections de données publiques / Public-record collection definitions. |
| [coverage.json](../src/contracts/coverage.json) | Portée et attentes des contrôles par profil / Per-profile scope and coverage expectations. |

## Vérification des liens / Link audit — 2026-11-28

**81 adresses distinctes** ont été comparées aux URL exactes des manifestes ou des contrôles de `reports/review.json`. Certaines interviennent dans plusieurs domaines. Le statut sous chaque entrée est celui d’une requête HEAD, redirections HTTPS suivies, sans récupérer le fichier. Résultats : **72 HTTP 200, 6 HTTP 403, 1 redirection vers HTTP non suivie, 1 échec DNS et 1 échec de validation TLS**. Une lecture distante ou une notice indexée a servi à vérifier le sujet et, lorsque c’était possible, la table, l’identifiant ou l’exercice. Un mot repéré dans une page confirme uniquement sa présence. Les cas où la table exacte ou les valeurs restent à vérifier sont signalés. Les liens de secours sont distincts des 81 références originales.

**Audit results.** Of 81 distinct cited addresses, 72 returned HTTP 200, six returned 403, one redirected to HTTP, one failed DNS resolution and one failed TLS validation. HTTPS redirects were followed during header checks. Alternative links are outside this count.

**Reading the labels.** Each status records the direct HTTPS header check of the URL cited by the project. A matching text marker, an indexed publisher record and a working mirror are different levels of evidence. A 403 may coexist with an identifiable reference; a 200 can serve a challenge page. Use the collection manifest or the review entry for the precise scientific scope. This index covers explicit URLs in the listed manifest and review fields; additional citations also occur in free-text numeric controls.

## Astronomie / Astronomy

- [Flat Lambda-CDM luminosity distance at z=1 without radiation](<https://bdyne.us/tools/flat-lcdm-cosmological-distances/>) — [redshift_distance](../generated/astronomy/redshift_distance/manifest.json)  
  **HTTP 200** · Exemple indexé : z = 1, H₀ = 70, Ωm = 0,3.<br>  Indexed example with z = 1, H₀ = 70 and Ωm = 0.3.
- [Hipparcos parallax distance of Sirius](<https://cosmos.phy.tufts.edu/~danilo/AST31/Material/Tables.pdf>) — [astrometric_catalogue](../generated/astronomy/astrometric_catalogue/manifest.json)  
  **HTTP 200** · PDF identifié ; la ligne Sirius doit être vérifiée visuellement (texte non extractible lors du contrôle).<br>  PDF identified. The Sirius row needs visual inspection because its text could not be extracted during the check.
- [Louisville Proxima Centauri example: published 768.5 mas, distance rounded to 1.30 pc](<https://prancer.physics.louisville.edu/modules/observable_astronomy/index.html>) — [astrometric_catalogue](../generated/astronomy/astrometric_catalogue/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Proxima`.
- [JPL approximate positions](<https://ssd.jpl.nasa.gov/planets/approx_pos.html>) — [ephemeris](../generated/astronomy/ephemeris/manifest.json), [orbital_elements](../generated/astronomy/orbital_elements/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Kepler`.
- [Physical parameters of all eight planets](<https://ssd.jpl.nasa.gov/planets/phys_par.html>) — [body_properties/jpl-planets](../generated/astronomy/body_properties/jpl-planets/manifest.json)  
  **HTTP 200** · Table des paramètres physiques des planètes du JPL.<br>  JPL planetary physical parameters table.
- [Physical parameters of the 46 satellites tabulated by JPL](<https://ssd.jpl.nasa.gov/sats/phys_par/>) — [body_properties/jpl-satellites](../generated/astronomy/body_properties/jpl-satellites/manifest.json)  
  **HTTP 200** · Table des satellites du JPL ; voir aussi la démonstration de Charon dans le rapport.<br>  JPL satellite table. See the Charon discrepancy analysis in the review.
- [Proxima Centauri distance inferred from the historical Ohio State parallax, arcsec to parsecs](<https://www.astronomy.ohio-state.edu/ryden.1/ast292_1.html>) — [astrometric_catalogue](../generated/astronomy/astrometric_catalogue/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Proxima`.

## Biologie / Biology

- [Palmer penguins by species and island](<https://allisonhorst.github.io/palmerpenguins/articles/intro.html>) — [ecological_observation](../generated/biology/ecological_observation/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `island`.
- [Four-week rosette diameter by Arabidopsis accession](<https://doi.org/10.1093/aob/mct209>) — [biodiversity_traits/rosette-four-weeks](../generated/biology/biodiversity_traits/rosette-four-weeks/manifest.json)  
  **HTTP 403** · Article identifié ; tableau 1 et lignes de génotypes consultables chez [Oxford Academic](https://academic.oup.com/aob/article/112/7/1439/2768961).<br>  Article identified. Table 1 and the genotype rows are available at the linked Oxford Academic page.
- [Daily thermal accumulation at mean 75 F and base 50 F; not a calendar event](<https://mrcc.purdue.edu/resources/growing-degree-day-description>) — [phenology_event](../generated/biology/phenology_event/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `base`.
- [Longitudinal height measurements of loblolly pines](<https://stat.ethz.ch/R-manual/R-devel/library/datasets/html/Loblolly.html>) — [biodiversity_traits/loblolly-growth](../generated/biology/biodiversity_traits/loblolly-growth/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `height`.
- [Five orange trees followed for seven measurements each](<https://stat.ethz.ch/R-manual/R-devel/library/datasets/html/Orange.html>) — [biodiversity_traits/orange-growth](../generated/biology/biodiversity_traits/orange-growth/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `circumference`.
- [Dried plant weight by experimental group](<https://stat.ethz.ch/R-manual/R-devel/library/datasets/html/PlantGrowth.html>) — [biostatistical_cohort_summary/plant-growth](../generated/biology/biostatistical_cohort_summary/plant-growth/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `weight`.
- [Reynolds (1994), Body Temperature Series of Two Beavers](<https://stat.ethz.ch/R-manual/R-devel/library/datasets/html/beavers.html>) — [physiological_series/beaver-1](../generated/biology/physiological_series/beaver-1/manifest.json), [physiological_series/beaver-2](../generated/biology/physiological_series/beaver-2/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `temperature`.
- [NCBI Taxonomy: accepted name, species rank and basionym](<https://www.ncbi.nlm.nih.gov/Taxonomy/Browser/wwwtax.cgi?id=3702>) — [taxonomic_reference](../generated/biology/taxonomic_reference/manifest.json)  
  **HTTP 200** · La fiche indexée confirme Arabidopsis thaliana, TaxID 3702. La lecture automatisée directe présente un contrôle anti-robot.<br>  The indexed record confirms Arabidopsis thaliana, TaxID 3702. Automated direct access encountered a bot check.

## Chimie / Chemistry

- [Tabulated molar isobaric heat capacity of helium](<https://janaf.nist.gov/tables/He-001.html>) — [heat_capacity_curve/janaf-helium](../generated/chemistry/heat_capacity_curve/janaf-helium/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Helium`.
- [Aqueous acetic and formic acid dissociation](<https://oaktrust.library.tamu.edu/server/api/core/bitstreams/01df6b35-18be-4c31-9ee2-1b887cf913b0/content>) — [acid_base_dissociation](../generated/chemistry/acid_base_dissociation/manifest.json)  
  **HTTP 403** · Repère retrouvé dans le texte consulté / text marker: `acetic`.
- [Hydrogen peroxide concentration over time](<https://openstax.org/books/chemistry-atoms-first/pages/17-4-integrated-rate-laws>) — [kinetic_rate_law](../generated/chemistry/kinetic_rate_law/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `peroxide`.
- [Sucrose molarity](<https://openstax.org/books/chemistry/pages/3-3-molarity>) — [solution_composition](../generated/chemistry/solution_composition/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `sucrose`.
- [SCHOTT N-BK7 internal transmittance](<https://us.shop.schott.com/advanced-optics/en/Optical-Glass/SCHOTT-N-BK7/c/glass-SCHOTT%20N-BK7%C2%AE>) — [spectrum](../generated/chemistry/spectrum/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `300`.
- [Synthetic halite, indexed (200) reflection](<https://www.handbookofmineralogy.org/pdfs/halite.pdf>) — [crystal_structure](../generated/chemistry/crystal_structure/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `3.258`.

## Géologie / Geology

- [Albuquerque borehole vertical channel sensitivities](<https://ds.iris.edu/mda/IU/ANMO/00/BHZ/>) — [instrument_response/anmo-bhz](../generated/geology/instrument_response/anmo-bhz/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Sensitivity`.
- [Glaciological investigations in Norway 2023](<https://publikasjoner.nve.no/rapport/2024/rapport2024_22.pdf>) — [glacier_mass_balance/hellstugubreen-2023](../generated/geology/glacier_mass_balance/hellstugubreen-2023/manifest.json)  
  **HTTP 200** · NVE 22/2024, section Hellstugubreen identifiée dans le document indexé.<br>  The indexed NVE report 22/2024 contains the Hellstugubreen section.
- [Selected sampled lithologies at Bond Creek](<https://pubs.usgs.gov/of/1992/0122/report.pdf>) — [stratigraphic_column/bond-creek](../generated/geology/stratigraphic_column/bond-creek/manifest.json)  
  **HTTP 200** · Bond Creek identifié dans le rapport USGS indexé ; le contrôle HTTP ne vérifie pas les lithologies ligne par ligne.<br>  The indexed USGS report identifies Bond Creek. The HTTP check did not verify each lithology.
- [AK135 values on both sides of repeated depth interfaces](<https://raw.githubusercontent.com/obspy/obspy/master/obspy/taup/data/ak135.tvel>) — [earth_velocity_model/ak135-interfaces](../generated/geology/earth_velocity_model/ak135-interfaces/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `35.`.
- [USGS volcano-location exercise, third receiver, homogeneous 3 km path at 6 km/s](<https://volcanoes.usgs.gov/about/edu/predict/text_only.php>) — [phase_pick](../generated/geology/phase_pick/manifest.json)  
  **HTTP 200** · Exercice pédagogique USGS identifié dans la page indexée ; conditions chiffrées à retrouver dans l’exercice.<br>  The indexed USGS page identifies the teaching exercise. Its numerical conditions still require inspection.

## Mathématiques / Maths

- [Simple harmonic oscillator, analytical solution](<https://docs.sciml.ai/DiffEqDocs/v8.0/examples/classical_physics/>) — [ode_initial_value/harmonic-oscillator](../generated/maths/ode_initial_value/harmonic-oscillator/manifest.json)  
  **HTTP 200** · Exemple d’oscillateur identifié dans la [documentation SciML courante](https://docs.sciml.ai/DiffEqDocs/stable/examples/classical_physics/). La citation locale vise spécifiquement v8.0.<br>  The linked current SciML documentation contains the oscillator example. The local citation specifically refers to v8.0.
- [Definite integral of a cubic](<https://docs.scipy.org/doc/scipy/reference/generated/scipy.integrate.simpson.html>) — [quadrature_problem/scipy-cubic](../generated/maths/quadrature_problem/scipy-cubic/manifest.json)  
  **HTTP 200** · Documentation de la quadrature de Simpson et exemple de fonction cubique.<br>  Documentation of Simpson’s quadrature with a cubic-function example.
- [Symmetric near-singular matrix with two published low eigenvalues](<https://docs.scipy.org/doc/scipy/reference/generated/scipy.linalg.eigh.html>) — [eigenproblem/scipy-eigh](../generated/maths/eigenproblem/scipy-eigh/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `eigenvalues`.
- [SciPy Sylvester Hadamard matrices](<https://docs.scipy.org/doc/scipy/reference/generated/scipy.linalg.hadamard.html>) — [dense_tensor/hadamard](../generated/maths/dense_tensor/hadamard/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Hadamard`.
- [Undirected shortest paths from node zero](<https://docs.scipy.org/doc/scipy/reference/generated/scipy.sparse.csgraph.dijkstra.html>) — [sparse_tensor/scipy-adjacency](../generated/maths/sparse_tensor/scipy-adjacency/manifest.json), [weighted_graph/scipy-dijkstra](../generated/maths/weighted_graph/scipy-dijkstra/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `shortest`.
- [Finite discrete uniform distribution](<https://docs.scipy.org/doc/scipy/reference/generated/scipy.stats.randint.html>) — [probability_distribution/uniform-die](../generated/maths/probability_distribution/uniform-die/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `probability mass`.
- [Manufactured two-dimensional Poisson problem on a unit square](<https://jsdokken.com/dolfinx-tutorial/chapter1/fundamentals.html>) — [pde_boundary_value/poisson-square](../generated/maths/pde_boundary_value/poisson-square/manifest.json)  
  **HTTP 200** · La page historique redirige dans le lecteur. [Chapitre de l’auteur sur le problème de Poisson](https://jsdokken.com/dolfinx-tutorial/main/chapter1/fundamentals.html).<br>  The historical page redirects in the viewer. The linked author’s chapter covers the Poisson problem.
- [Euclidean space in spherical coordinates](<https://mathworld.wolfram.com/SphericalCoordinates.html>) — [manifold_coordinates/spherical](../generated/maths/manifold_coordinates/spherical/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Spherical`.
- [Four-sample shifted unit impulse](<https://numpy.org/doc/stable/reference/generated/numpy.fft.rfft.html>) — [discrete_signal/numpy-impulse](../generated/maths/discrete_signal/numpy-impulse/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Examples`.
- [Piecewise linear interpolation with endpoint extension](<https://numpy.org/doc/stable/reference/generated/numpy.interp.html>) — [interpolation_problem/numpy-interp](../generated/maths/interpolation_problem/numpy-interp/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Examples`.
- [Nonsymmetric linear system](<https://numpy.org/doc/stable/reference/generated/numpy.linalg.solve.html>) — [linear_system/numpy-solve](../generated/maths/linear_system/numpy-solve/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Examples`.
- [Repeated observations on five individuals](<https://stat.ethz.ch/R-manual/R-devel/library/datasets/html/Orange.html>) — [statistical_sample/orange-longitudinal](../generated/maths/statistical_sample/orange-longitudinal/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `circumference`.
- [NIST Statistical Reference Datasets NumAcc1](<https://www.itl.nist.gov/div898/strd/univ/data/NumAcc1.dat>) — [statistical_sample/nist-numacc1](../generated/maths/statistical_sample/nist-numacc1/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Certified`.
- [Branin-Hoo function](<https://www.sfu.ca/~ssurjano/branin.html>) — [optimization_problem/branin](../generated/maths/optimization_problem/branin/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `minima`.

## Météorologie / Meteorology

- [EOS-80 surface density, 0 C IPTS-68 and salinity 0 PSS-78, 0 dbar gauge](<https://pyoceans.github.io/python-seawater/eos80.html#seawater.eos80.dens0>) — [ocean_profile](../generated/meteorology/ocean_profile/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `dens0`.
- [Two 30-year averages of annual temperatures in New Haven](<https://stat.ethz.ch/R-manual/R-devel/library/datasets/html/nhtemp.html>) — [climate_normal/new-haven](../generated/meteorology/climate_normal/new-haven/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `New Haven`.
- [Pittsfield MA daily precipitation and monthly total](<https://www.weather.gov/media/aly/Climate/LCD/PSF/2023/psflcdjun23.pdf>) — [precipitation_accumulation](../generated/meteorology/precipitation_accumulation/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `6.30`.

## Physique / Physics

- [Lower wall (no slip)](<https://columbia.edu/cu/gsapp/BT/RESEARCH/Arch-atmos/plates.html>) — [fluid_flow_field](../generated/physics/fluid_flow_field/manifest.json)  
  **HTTP 403** · Repère retrouvé dans le texte consulté / text marker: `viscosity`.
- [Calculation of equivalent resistance](<https://openstax.org/books/physics/pages/19-2-series-circuits>) — [circuit_network](../generated/physics/circuit_network/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `series`.
- [100 kg crate, horizontal floor, kinetic coefficient 0.30; printed force to two significant digits](<https://openstax.org/books/university-physics-volume-1/pages/6-2-friction>) — [tribology_measurement](../generated/physics/tribology_measurement/manifest.json)  
  **HTTP 200** · Exemple retrouvé : caisse de 100 kg, charge normale de 980 N, coefficient cinétique de 0,30 et force publiée de 290 N (deux chiffres significatifs).<br>  The example specifies a 100 kg crate, 980 N normal force, kinetic friction coefficient 0.30 and a published force of 290 N to two significant figures.
- [N-BK7 refractive index at 2.3254 micrometres](<https://us.shop.schott.com/advanced-optics/en/Optical-Glass/SCHOTT-N-BK7/c/glass-SCHOTT%20N-BK7%C2%AE>) — [optical_material](../generated/physics/optical_material/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `300`.
- [Air density at standard-atmosphere levels](<https://www.pdas.com/atmosTable2SI.html>) — [material_property/pdas-standard-air](../generated/physics/material_property/pdas-standard-air/manifest.json)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `density`.

## Références complémentaires du rapport / Additional review evidence

Ces liens apparaissent dans les contrôles détaillés. Recherchez le profil indiqué dans [review.json](../reports/review.json) pour retrouver les valeurs et le contexte. / These references occur in detailed checks. Search the indicated profile in the review for values and context.

- [biology/biodiversity_traits](<https://arabidopsisunpak.org/wp-content/uploads/2016/07/unPAK-CURE-Phenotype-Measurement-Protocols.pdf>) — Identification d’Arabidopsis et diamètre en millimètres ; trajectoire de croissance et stade de montaison non vérifiés<br>  Arabidopsis identification and diameter in millimetres; growth trajectory and bolting stage unverified  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `rosette`.
- [biology/movement_track](<https://clementcalenge.r-universe.dev/adehabitatLT/doc/adehabitatLT.pdf>) — Distance de Brock entre deux positions observées<br>  Brock distance between observed fixes  
  **HTTP 403** · Repère retrouvé dans le texte consulté / text marker: `Brock`.
- [meteorology/cloud_observation](<https://data.ntsb.gov/Docket/Document/docBLOB?ID=40342696&FileExtension=.PDF&FileName=Meteorology+5+-+Factual+Report+of+Group+Chairman-Master.PDF>) — Décodage à entrées identiques ; la prévision de nébulosité reste hors du contrôle<br>  same-input decoding, not a cloud forecast  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `METAR`.
- [geology/seismic_station](<https://docs.fdsn.org/projects/source-identifiers/en/v1.0/channel-codes.html>) — Composante Z ascendante selon la FDSN, à moins de cinq degrés de la verticale ; site virtuel<br>  FDSN Z upward component, within five degrees of vertical; location remains virtual  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `band`.
- [geology/instrument_response](<https://docs.fdsn.org/projects/stationxml/en/latest/reference.html>) — Unités FDSN de conversion des vitesses en comptes ; le gain du modèle ne provient pas d’un étalonnage instrumental<br>  FDSN velocity-to-count stage units; model gain has no instrument calibration  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Sensitivity`.
- [geology/seismic_event](<https://doi.org/10.5047/eps.2011.06.050>) — Conversion du moment en magnitude à entrées identiques<br>  same-input moment-to-magnitude calculation only  
  **HTTP 302 → HTTP** · Le DOI redirige vers HTTP. [Article de Yoshida et al. en HTTPS](https://link.springer.com/article/10.5047/eps.2011.06.050) : moment de 4,3 × 10²² N·m et Mw 9,0.<br>  The DOI redirects to HTTP. The linked HTTPS article by Yoshida et al. gives a moment of 4.3 × 10²² N·m and Mw 9.0.
- [astronomy/filter_response, astronomy/sky_image, chemistry/spectrum](<https://github.com/opencv/opencv/blob/4.10.0/modules/imgproc/src/smooth.dispatch.cpp>) — Calcul gaussien indépendant aux mêmes coordonnées, normalisé à un maximum de 1<br>  Independent Gaussian model implementation, sampled at identical coordinates and normalized to unit peak  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Gaussian`.
- [physics/tribology_measurement](<https://gradebuddy.com/doc/3582137/lab-report-3-friction/>) — Force de frottement réservée au contrôle, comparée à un modèle dont le coefficient constant est déduit à 0,735 N<br>  Held-out friction force versus constant coefficient inferred at 0.735 N  
  **HTTP 403** · Rapport de laboratoire étudiant de Benjamin Yin identifié dans l’index ; accès automatisé direct refusé. Source des mesures bois/feutre, sans incertitude instrumentale établie.<br>  The index identifies Benjamin Yin’s student laboratory report. Direct automated access was refused. It supplies the wood/felt measurements with no established instrument uncertainty.
- [chemistry/spectrum](<https://media.schott.com/api/public/content/41e799d0bf874807a0bb8e702fbb75b5?v=54856406>) — Transmission interne de 25 mm de verre SCHOTT N-BK7<br>  internal transmittance, 25 mm of SCHOTT N-BK7  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `300`.
- [chemistry/crystal_structure](<https://nvlpubs.nist.gov/nistpubs/Legacy/circ/nbscircular539v2.pdf>) — Halite synthétique, réflexion indexée (111)<br>  Synthetic halite, indexed (111) reflection  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `3.258`.
- [physics/electromagnetic_field](<https://openstax.org/books/college-physics-ap-courses/pages/24-2-production-of-electromagnetic-waves>) — Neuf phases exactes sur chacune des deux ondes publiées, l’une spatiale et l’autre temporelle<br>  Nine exact phase samples on each of two published waveforms, one spatial and one temporal  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `24.8`.
- [biology/physiological_series](<https://physionet.org/files/cardiac-output/1.0.0/doc/CO-from-ABP.pdf>) — Seuils de rejet de la table 3.2 de PhysioNet pour les pressions systolique, diastolique et pulsée à chaque battement simulé ; portée non clinique<br>  PhysioNet Table 3.2 systolic, diastolic and pulse-pressure rejection criteria per model beat; not clinical validation  
  **HTTP 200** · Rapport PhysioNet sur l’estimation du débit cardiaque également identifiable dans les [archives de PhysioNet](https://archive.physionet.org/physiotools/cardiac-output/doc/CO-from-ABP.pdf).<br>  The linked PhysioNet archive also identifies the report on cardiac output estimation.
- [biology/ecological_interactions](<https://pmc.ncbi.nlm.nih.gov/articles/PMC12178948/>) — Association alimentaire larvaire publiée ; jardin et saison simulés<br>  Published larval feeding association only; model garden and season are simulated  
  **HTTP 200** · Article identifié par PMCID PMC12178948 ; le lecteur direct présente une vérification humaine.<br>  Article identified by PMCID PMC12178948. Direct access presented a human-verification challenge.
- [chemistry/species](<https://pubchem.ncbi.nlm.nih.gov/compound/123332>) — Formule moléculaire et charge formelle<br>  Molecular formula and formal charge  
  **HTTP 200** · Identité indexée confirmée : oxonium, CID 123332.<br>  Indexed identity confirmed: hydronium, CID 123332.
- [chemistry/species](<https://pubchem.ncbi.nlm.nih.gov/compound/961>) — Formule moléculaire et charge formelle<br>  Molecular formula and formal charge  
  **HTTP 200** · Identité indexée confirmée : hydroxyde, CID 961.<br>  Indexed identity confirmed: hydroxide, CID 961.
- [chemistry/species](<https://pubchem.ncbi.nlm.nih.gov/compound/962>) — Formule moléculaire et charge formelle<br>  Molecular formula and formal charge  
  **HTTP 200** · Identité indexée confirmée : eau, CID 962.<br>  Indexed identity confirmed: water, CID 962.
- [physics/acoustic_measurement, physics/material_property](<https://public.websites.umich.edu/~mejn/tsom/chapters/chapter1.pdf>) — Treize entrées de la table 1.1 à la pression atmosphérique standard, tolérance d’une unité du dernier chiffre imprimé<br>  All 13 entries of Table 1.1 at standard atmospheric pressure; comparison allowance one unit of the last printed digit  
  **HTTP 403** · Repère retrouvé dans le texte consulté / text marker: `sound`.
- [geology/drainage_network](<https://pubs.usgs.gov/publication/sir20255031/full>) — Aire amont cumulée selon l’USGS ; aucune aire drainée intermédiaire à la jonction du réseau en Y<br>  USGS cumulative upstream area; junction with no intervening drainage in this Y network  
  **HTTP 200** · Guide USGS NHDPlus HR identifié par sa [notice SIR 2025–5031](https://pubs.usgs.gov/publication/sir20255031). Le réseau en Y est le cas de calcul SciForge.<br>  The linked USGS record SIR 2025–5031 identifies the NHDPlus HR guide. SciForge supplies the Y-network calculation.
- [meteorology/vertical_sounding, meteorology/wind_profile](<https://raw.githubusercontent.com/Unidata/MetPy/5edfa0186fb0d01ef6d29319c6c2a496a888fb28/staticdata/20110522_OUN_12Z.txt>) — Tous les niveaux admissibles comparés au fichier source à colonnes de largeur fixe<br>  all eligible levels against fixed-width source  
  **HTTP 200** · Identité du fichier confirmée sans transfert du sondage : à la révision MetPy citée, l’ETag renvoyé par l’API GitHub vaut `bde30fa95f5f9c16311e22b88c34d7c1b3543159`, identique à l’identifiant de blob calculé par `git hash-object` sur la copie locale `oun.txt`.<br>  At the cited MetPy revision the GitHub API returned ETag bde30fa95f5f9c16311e22b88c34d7c1b3543159, equal to the Git blob ID computed from the local oun.txt. The sounding itself was not transferred.
- [astronomy/filter_response](<https://raw.githubusercontent.com/desihub/speclite/main/speclite/data/filters/sdss2010-r.ecsv>) — Réponse de la bande r du SDSS reconstruite à partir d’une longueur d’onde sur deux<br>  SDSS r-band response reconstructed from alternating wavelength samples  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `wavelength`.
- [geology/earth_velocity_model](<https://raw.githubusercontent.com/obspy/obspy/master/obspy/taup/data/iasp91.tvel>) — Toutes les profondeurs, vitesses P et S, masses volumiques et valeurs de part et d’autre des interfaces<br>  all depths, P/S velocities, densities and interface sides  
  **HTTP 200** · Fichier numérique du modèle IASP91 dans ObsPy. La branche master peut évoluer.<br>  Numerical IASP91 model file in ObsPy. The master branch may change.
- [geology/elevation_grid](<https://raw.githubusercontent.com/wch/r-source/trunk/src/library/datasets/data/volcano.R>) — Huit altitudes de Maunga Whau réservées au contrôle, comparées à l’interpolation des nœuds grossiers voisins<br>  Eight held-out Maunga Whau map heights against interpolation of adjacent coarse nodes  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `volcano`.
- [meteorology/ensemble_forecast](<https://scores.readthedocs.io/en/stable/tutorials/CRPS_for_Ensembles.html>) — Score probabiliste CRPS empirique pour les dix membres de prévision publiés<br>  Empirical ensemble CRPS for ten published forecast members  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `fair`.
- [astronomy/sky_image](<https://spacemath.gsfc.nasa.gov/SMBooks/SMBook5.pdf>) — Moyenne de neuf images recalées, comparée au résultat arrondi de la NASA<br>  Mean across nine registered frames, against NASA's rounded answer  
  **Connexion non établie / Connection failed** · Domaine historique non résolu. [Copie du même manuel, problème 63 et corrigé, pages PDF 140–141](https://assets.ctfassets.net/pc40tpn1u6ef/file-22109/499d3c775774ce13242b4f6b93d961f4/18501-469599main_Space_Math_V.pdf#page=140) : cinq pixels, neuf trames, moyennes 116, 115, 130, 117 et 116.<br>  The historical domain did not resolve. The linked copy of the same manual contains problem 63 and its answer on PDF pages 140–141: five pixels, nine frames and means of 116, 115, 130, 117 and 116.
- [geology/elevation_grid](<https://stat.ethz.ch/R-manual/R-devel/library/datasets/html/volcano.html>) — Huit altitudes de Maunga Whau réservées au contrôle, comparées à l’interpolation des nœuds grossiers voisins<br>  Eight held-out Maunga Whau map heights against interpolation of adjacent coarse nodes  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Maunga`.
- [meteorology/ensemble_forecast, meteorology/forecast_grid, meteorology/weather_analysis_grid](<https://tutorial.xarray.dev/intermediate/datastructures-intermediate.html>) — Températures intérieures et de bord reconstruites à partir des quatre coins de la grille grossière<br>  Interior and edge temperatures reconstructed from the four coarse-grid corners  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `air`.
- [biology/abundance_sample](<https://wiatri.net/inventory/rareplants/volunteer/docs/populationSizeEstimation.pdf>) — Protocole WDNR de dénombrement sur un mètre carré ; densité agrégée, sans recensement de terrain<br>  WDNR one-square-metre enumeration protocol; pooled density, not a field census  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `population`.
- [biology/anthropometric_segments](<https://www.fmed.uba.ar/sites/default/files/2025-04/Parametros%20de%20segmentos%20corporales-%20Robertson%20et%20al%20%20_chapter%202.pdf>) — Reconstruction du rayon de giration adimensionné par le théorème des axes parallèles<br>  Parallel-axis reconstruction of dimensionless radius of gyration  
  **Connexion non établie / Connection failed** · Le certificat TLS du serveur n’a pas été validé par ce poste. Le tableau 3.2 de Robertson est identifiable dans la copie indexée.<br>  This machine could not validate the TLS certificate. Robertson’s table 3.2 was identifiable in the indexed copy.
- [astronomy/body_properties](<https://www.hou.usra.edu/meetings/lpsc2016/pdf/2176.pdf>) — Masse volumique moyenne<br>  mean density  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Charon`.
- [meteorology/station_metadata](<https://www.mesonet.org/files/materials/mesonet.pdf>) — Hauteur de la mesure supplémentaire du vent ; les mesures principales du vent et de température ont des hauteurs différentes<br>  Height of supplemental wind measurement only; primary wind and air temperature heights differ  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `station`.
- [meteorology/storm_track](<https://www.nhc.noaa.gov/data/tcr/AL122005_Katrina.pdf>) — Position à mi-intervalle reconstruite entre deux relevés espacés de six heures, comparée à la trajectoire de référence du NHC<br>  Six-hour midpoint reconstruction vs NHC best track  
  **HTTP 200** · Rapport NHC sur Katrina identifié ; tableau 1 du best track d’août 2005.<br>  NHC Katrina report identified, including table 1 of the August 2005 best track.
- [biology/phenology_event](<https://www.nps.gov/subjects/cherryblossom/bloom-watch.htm>) — Date du pic de floraison au Tidal Basin réservée au contrôle, à 70 % de fleurs de cerisier Yoshino ouvertes<br>  Held-out Tidal Basin peak bloom date (70% of Yoshino blossoms open)  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `Puffy`.
- [geology/radiometric_measurement](<https://www.phys.hawaii.edu/~teb/PFFP_radioactivity_reading.pdf>) — Table analytique de décroissance du carbone 14 à quatre âges, demi-vie fixée à 5 730 ans ; aucune mesure de spécimen<br>  Published analytical C-14 decay table, four explicit ages, fixed 5730-year half-life; no specimen measurements  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `half-life`.
- [meteorology/ocean_profile](<https://www.teos-10.org/pubs/gsw/html/gsw_CT_from_t.html>) — Mesure réservée dans un profil vertical, comparée à une reconstruction linéaire en pression marine<br>  Held-out vertical cast measurement vs linear reconstruction in sea pressure  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `gsw_CT_from_t`.
- [meteorology/forecast_grid, meteorology/weather_analysis_grid](<https://www2.mmm.ucar.edu/wrf/users/workshops/WS2009/Tutorials/MET_Tutorial_20090626.pdf>) — Masque de 5 × 5 observé ou prévu, aire de l’événement divisée par l’aire totale<br>  Observed or forecast 5x5 mask: event area divided by total area  
  **HTTP 200** · Repère retrouvé dans le texte consulté / text marker: `MODE`.
