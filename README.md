<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# SciForge Dataset

## Français

La branche orpheline `datasets` du dépôt GitHub `rayanmorel381-beep/Sciforge` publie les données scientifiques de SciForge. Elle possède son propre historique et son propre cycle de publication. Le moteur et le hub restent sur `main`. Le générateur Rust de cette branche utilise le hub pour calculer les résultats et les comparer aux références documentées.

**Consulter les données.** Le hub identifie le commit de `datasets`, lit le [catalogue](catalogue.json), puis récupère les ressources demandées à cette même révision. Aucun clonage ni téléchargement préalable de la collection complète n’est nécessaire. Les données sont distribuées depuis GitHub, séparément des crates sur crates.io et de l’arbre source de `main`. Une copie locale, une redistribution ou un usage commercial des données couvertes par la MIT sont autorisés.

**Auditer un résultat.** Conservez le SHA du commit consulté. Retrouvez le fichier et son empreinte dans le catalogue, vérifiez son [schéma](schemas/), puis consultez les [références](references/), le [rapport par profil](review.json) et le [journal des exécutions](benchmark-report.jsonl). Le [code du générateur](src/) et le [rapport de mise à jour](update-report.json) sont consultables à la même révision.

**Droits et dépôt officiel.** Rayan distribue ses données originales sous la [licence MIT](LICENSE). Conservez la notice de copyright et le texte de permission lors de la redistribution. Les éléments tiers conservent leurs propres conditions. Rayan administre le dépôt officiel et son accord explicite est requis pour y apporter une modification. Cette règle concerne l’écriture dans le dépôt officiel. Chacun peut modifier et redistribuer sa propre copie des données sous MIT.

## English

The orphan `datasets` branch of the `rayanmorel381-beep/Sciforge` GitHub repository publishes SciForge scientific data. It has its own history and release cycle. The engine and hub live on `main`. The Rust generator on this branch uses the hub to compute results and compare them with documented references.

**Accessing data.** The hub resolves `datasets` to a commit, reads the [catalogue](catalogue.json), and retrieves requested resources at that same revision. Users can access individual resources without first cloning or downloading the entire collection. GitHub serves the data separately from the crates on crates.io and the source tree on `main`. Local copies, redistribution and commercial use of MIT-covered data are permitted.

**Auditing a result.** Record the commit SHA. Locate the file and its digest in the catalogue, check its [schema](schemas/), then consult the [references](references/), [per-profile review](review.json) and [run reports](benchmark-report.jsonl). The [generator source](src/) and [update report](update-report.json) are available at the same revision.

**Rights and official repository.** Rayan releases his original dataset material under the [MIT License](LICENSE). Retain the copyright and permission notices when redistributing it. Third-party material retains its own terms. Rayan administers the official repository and requires explicit approval for changes to it. This governs write access to the official repository. Anyone may modify and redistribute their own copy of MIT-covered data.
