<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# SciForge Dataset

**[Documentation du projet / Project manual](docs/README.md)** · [Notice d’utilisation / User guide](docs/usage.md) · [Sources de comparaison / Comparison sources](docs/sources.md) · [Dépannage / Troubleshooting](docs/help.md) · [Contribuer / Contributing](CONTRIBUTING.md)

[Auditer un champ parmi les 98 profils / Audit a field across 98 profiles](docs/profiles.md)


[Première vérification locale / First local verification](docs/getting-started.md) · [Intégration Rust / Rust integration](docs/integration.md) · [Maintenance / Operations](docs/maintenance.md) · [Validation avant publication / Release review](docs/publication.md)

| Dossier | Contenu / Contents |
|---|---|
| [references/](references/) | Sources extérieures à SciForge utilisées pour les comparaisons, extraits documentés et registre amont. / External comparison sources, documented extracts and upstream registry. |
| [schemas/](schemas/) | Schémas communs et schémas des profils des sept domaines. / Shared and domain-specific schemas. |
| [generated/](generated/) | Catalogue, collections et liaisons de provenance produits par le générateur SciForge. Le chemin de chaque entrée du catalogue est relatif à ce dossier. / Generated catalogue, collections and provenance bindings. Catalogue paths resolve relative to this directory. |
| [reports/](reports/) | Écarts, témoins, explications et limites par profil dans [review.json](reports/review.json), synthèse de la dernière mise à jour et journal des exécutions. / Per-profile discrepancies, evidence, explanations and limitations, update summary and run log. |

## Français

La branche orpheline `datasets` du dépôt GitHub `rayanmorel381-beep/Sciforge` publie les données scientifiques de SciForge. Elle possède son propre historique et son propre cycle de publication. Le moteur et le hub restent sur `main`. Le générateur Rust de cette branche utilise le hub pour calculer les résultats et les comparer aux références documentées.

**Consulter les données.** Le hub identifie le commit de `datasets`, lit le [catalogue](generated/catalogue.json), puis récupère les ressources demandées à cette même révision. Aucun clonage ni téléchargement préalable de la collection complète n’est nécessaire. Les données sont distribuées depuis GitHub, séparément des crates sur crates.io et de l’arbre source de `main`. Une copie locale, une redistribution ou un usage commercial des données couvertes par cette licence sont autorisés.

**Auditer un résultat.** Conservez le SHA du commit consulté. Retrouvez le fichier et son empreinte dans le catalogue, vérifiez son [schéma](schemas/), puis consultez les [références](references/), le [rapport par profil](reports/review.json) et le [journal des exécutions](reports/benchmark-report.jsonl). Le [code du générateur](src/) et le [rapport de mise à jour](reports/update-report.json) sont consultables à la même révision.

**Droits et dépôt officiel.** Tout le projet `dataset/` relève de la [licence MIT avec clause de traçabilité](LICENSE), y compris le générateur Rust, ses tests, les schémas, la documentation et les données. Cette licence s’applique exclusivement au projet dataset/. Tout SciForge hors de dataset/ reste soumis aux conditions restrictives qui lui sont applicables. L’application conserve sa licence propriétaire. Conservez la notice de copyright et le texte de permission lors de la redistribution. Les éléments tiers conservent leurs propres conditions. Rayan administre le dépôt officiel et son accord explicite est requis pour y apporter une modification. Cette règle concerne l’écriture dans le dépôt officiel. Chacun peut modifier et redistribuer sa propre copie du projet dataset en conservant la référence obligatoire.

### Contenu d’une publication

Le catalogue couvre sept domaines : astronomie, biologie, chimie, géologie, mathématiques, météorologie et physique. Une entrée identifie une **collection** par son couple `id`–`version`. Plusieurs collections peuvent relever du même profil scientifique. Le SHA Git identifie l’instantané de la branche entière. La version du moteur et la version d’une collection peuvent évoluer séparément.

| Fichier ou répertoire | Ce que vous pouvez y vérifier |
|---|---|
| [catalogue.json](generated/catalogue.json) | Identifiant, version, chemin du fichier principal, taille en octets et empreinte SHA‑256. |
| [schemas/](schemas/) et manifeste de chaque collection | Structure attendue, ressources annexes, nature des données, sources et droits déclarés. |
| [lineage/](generated/lineage/) et [asset-lineage/](generated/asset-lineage/) | Liens entre les champs calculés, les opérations et les sorties rejouées, pour les lignes principales et les ressources annexes. |
| [src/](src/) et [references/](references/) | Générateur Rust et références documentées utilisées pour les contrôles. |
| [review.json](reports/review.json), [reports/update-report.json](reports/update-report.json) et [reports/benchmark-report.jsonl](reports/benchmark-report.jsonl) | Comparaisons par profil, bilan de génération et rapports d’exécution. Une empreinte correcte garantit l’identité des octets ; le rapport scientifique précise ce qui a été comparé et avec quelle tolérance. |

### Exemple d’audit reproductible : la halite

1. Dans le catalogue, recherchez `chemistry-crystal_structure`, version `1`. Ouvrez le [CSV principal](generated/chemistry/crystal_structure/data.csv) et son [manifeste](generated/chemistry/crystal_structure/manifest.json) au même SHA. Le CSV décrit une maille idéale de type CsCl. La comparaison avec la halite figure dans une ressource annexe.
2. Ouvrez [public-replay.json](generated/chemistry/crystal_structure/public-replay.json). Retrouvez la réflexion (111), les indices et l’arête de maille utilisée. Consultez la [provenance de cette ressource](generated/asset-lineage/chemistry/crystal_structure/public-replay.json) pour identifier l’opération rejouée.
3. Dans [review.json](reports/review.json), recherchez `Synthetic halite, indexed (111) reflection`. Le calcul avec une maille de 5,6404 Å donne 3,256486 Å ; le pic publié vaut 3,258 Å. Le rapport conserve l’écart, sa tolérance et une réflexion concordante. Une reproduction fidèle du calcul peut ainsi coexister avec un écart à la mesure.
4. Pour signaler une anomalie, indiquez le SHA, le profil, le fichier et la ligne ou le champ concernés, les entrées avec leurs unités, la valeur obtenue, la valeur attendue et la référence utilisée. Ces précisions permettent de distinguer une erreur de calcul, un problème de transcription et une différence de conditions expérimentales.

### Référence de provenance

Toute utilisation ou modification, même partielle ou interne, impose de conserver une référence à la licence (article 5). Pour une collection, indiquez son identifiant et sa version. Dans tous les cas, indiquez le SHA complet de la branche `datasets`, le chemin de la ressource et la licence à cette révision. Pour une version modifiée, décrivez les lignes, champs ou opérations concernés. Cette référence peut figurer dans le manifeste d’un dérivé, les métadonnées d’un export ou une notice accompagnant les résultats.

`SciForge Dataset | collection : <id>@<version> | révision : <SHA> | ressource : <chemin> | modifications : <description ou aucune> | licence : https://github.com/rayanmorel381-beep/Sciforge/blob/<SHA>/LICENSE`

### Publication et accès

Pour compiler localement, placez les deux copies de travail côte à côte, avec le moteur dans `../sciforge/`. Le générateur possède son propre workspace Cargo et son propre fichier de verrouillage.

À chaque push sur `datasets`, le workflow de cette branche assemble temporairement les sources du moteur et du générateur, génère les collections, puis les rejoue. Rayan examine l’artefact et approuve le commit audité avec le tag léger `dataset-approve-<ID de l’artefact>` avant sa publication sur `datasets`. Pour une citation ou un audit ultérieur, relevez le SHA complet en plus de l’identifiant et de la version de la collection. Pour une utilisation ponctuelle, le catalogue et le fichier choisi suffisent ; les rapports et les références peuvent être consultés séparément.

## English

The orphan `datasets` branch of the `rayanmorel381-beep/Sciforge` GitHub repository publishes SciForge scientific data. It has its own history and release cycle. The engine and hub live on `main`. The Rust generator on this branch uses the hub to compute results and compare them with documented references.

**Accessing data.** The hub resolves `datasets` to a commit, reads the [catalogue](generated/catalogue.json), and retrieves requested resources at that same revision. Users can access individual resources without first cloning or downloading the entire collection. GitHub serves the data separately from the crates on crates.io and the source tree on `main`. Local copies, redistribution and commercial use of data covered by this license are permitted.

**Auditing a result.** Record the commit SHA. Locate the file and its digest in the catalogue, check its [schema](schemas/), then consult the [references](references/), [per-profile review](reports/review.json) and [run reports](reports/benchmark-report.jsonl). The [generator source](src/) and [update report](reports/update-report.json) are available at the same revision.

**Rights and official repository.** The entire `dataset/` project is [licensed under MIT with a mandatory traceability condition](LICENSE), including the Rust generator, tests, schemas, documentation and data. This license applies exclusively to the dataset/ project. All of SciForge outside dataset/ remains subject to its applicable restrictive terms. The application retains its proprietary license. Retain the copyright and permission notices when redistributing it. Third-party material retains its own terms. Rayan administers the official repository and requires explicit approval for changes to it. This governs write access to the official repository. Anyone may modify and redistribute their own copy of the dataset project with the required provenance reference.

### What a publication contains

The catalogue covers astronomy, biology, chemistry, geology, mathematics, meteorology and physics. Each entry identifies a **collection** by its `id` and `version`. Several collections may use the same scientific profile. The Git SHA identifies the entire branch snapshot. Engine and collection versions can change independently.

| File or directory | What it lets you verify |
|---|---|
| [catalogue.json](generated/catalogue.json) | Collection ID, version, primary file path, byte size and SHA‑256 digest. |
| [schemas/](schemas/) and each collection manifest | Expected structure, additional resources, data type, cited sources and stated rights. |
| [lineage/](generated/lineage/) and [asset-lineage/](generated/asset-lineage/) | Bindings between calculated fields, operations and replayed outputs for primary records and additional resources. |
| [src/](src/) and [references/](references/) | Rust generator and documented references used by the checks. |
| [review.json](reports/review.json), [reports/update-report.json](reports/update-report.json) and [reports/benchmark-report.jsonl](reports/benchmark-report.jsonl) | Per-profile comparisons, generation summary and run reports. A matching digest establishes byte identity. The scientific review describes the comparison and its tolerance. |

### Reproducible audit example: halite

1. Find `chemistry-crystal_structure`, version `1`, in the catalogue. Open the [primary CSV](generated/chemistry/crystal_structure/data.csv) and its [manifest](generated/chemistry/crystal_structure/manifest.json) at the same SHA. The CSV describes an ideal CsCl-type cell. The halite comparison is in a separate resource.
2. In [public-replay.json](generated/chemistry/crystal_structure/public-replay.json), locate the (111) reflection, its indices and the cell edge. The [resource lineage](generated/asset-lineage/chemistry/crystal_structure/public-replay.json) identifies the replayed operation.
3. Search [review.json](reports/review.json) for `Synthetic halite, indexed (111) reflection`. A cell edge of 5.6404 Å gives 3.256486 Å; the published peak is 3.258 Å. The report retains the difference, tolerance and a passing reflection. A calculation can reproduce exactly and still differ from a measurement.
4. When reporting a discrepancy, include the SHA, profile, file and row or field, inputs and units, observed and expected values, and the source. These details help distinguish calculation errors, transcription errors and differences in experimental conditions.

### Provenance reference

Every use or modification, including partial or internal use, requires a retained license reference (section 5). For a collection, include its ID and version. In all cases, record the full commit SHA from the `datasets` branch, the resource path and the license at that revision. For modified material, identify the affected rows, fields or operations. The reference can accompany a derivative manifest, export metadata or a notice distributed with the results.

`SciForge Dataset | collection: <id>@<version> | revision: <SHA> | resource: <path> | changes: <description or none> | license: https://github.com/rayanmorel381-beep/Sciforge/blob/<SHA>/LICENSE`

### Publication and access

To build locally, keep the two working trees side by side, with the engine at `../sciforge/`. The generator has its own Cargo workspace and lockfile.

On each push to `datasets`, its workflow temporarily assembles the engine and generator sources, generates the collections and replays them. Rayan reviews the artifact and approves the audited commit with the lightweight tag `dataset-approve-<artifact ID>` before publication on `datasets`. To cite or audit a result later, record the full commit SHA alongside the collection ID and version. For individual access, read the catalogue and the selected file. Reports and references can be retrieved separately.
