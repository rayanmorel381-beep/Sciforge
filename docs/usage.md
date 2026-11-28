<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# Notice d’utilisation / User guide

Un `cargo build` lancé depuis ce dossier sélectionne les 53 cibles de la matrice SciForge. Chaque cible nécessite sa bibliothèque standard ainsi que les outils d’édition de liens appropriés. Pour exécuter le générateur ou ses tests, les exemples sélectionnent explicitement la cible de la machine. Le workflow compile depuis le répertoire temporaire du runner avec `--manifest-path` pour produire son exécutable Linux.

Running `cargo build` here selects the 53 targets in the SciForge matrix. Each target requires its standard library and suitable linker tooling. The examples explicitly select the host for tests and dataset generation. The workflow builds its Linux executable from the runner’s temporary directory using `--manifest-path`.

## Première exécution / First run

Le projet est un exécutable Rust indépendant. Placez les deux copies de travail côte à côte, avec cette branche dans un répertoire et le moteur dans `../sciforge/`. Le manifeste utilise le hub par chemin local. Depuis le répertoire contenant son [Cargo.toml](../Cargo.toml), vérifiez les deux révisions puis lancez les commandes ci-dessous. Le workflow utilise Rust 1.94.1. En mode `--frozen`, Cargo exige les dépendances verrouillées déjà en cache.

This is a standalone Rust executable. Keep the engine checkout at `../sciforge/` relative to the generator checkout. Run these commands from the generator directory. Record both commits to identify the generator and the engine used. The CI toolchain is Rust 1.94.1; frozen mode requires the locked dependencies in the local Cargo cache.

```bash
git rev-parse HEAD
git -C ../sciforge rev-parse HEAD
cargo test --frozen --target "$(rustc -vV | sed -n 's/^host: //p')"
cargo run --frozen --target "$(rustc -vV | sed -n 's/^host: //p')" -- update
cargo run --frozen --target "$(rustc -vV | sed -n 's/^host: //p')" -- audit
```

Après `update`, ouvrez `reports/update-report.json` pour le statut et les fichiers affectés, puis `reports/review.json` pour les conclusions scientifiques du candidat. Le journal `reports/benchmark-report.jsonl` contient les rapports des exécutions. Les collections d’une révision publiée se trouvent dans son dossier `generated/`. Une exécution locale ne les publie pas.

After an update, inspect `reports/update-report.json` for status and changed paths, then `reports/review.json` for the candidate’s scientific findings. Run reports are in `reports/benchmark-report.jsonl`. Published collections are under `generated/` on the branch. Local generation does not publish them.

## Référence des commandes / Command reference

Arguments après `cargo run --frozen --` / Arguments after `cargo run --frozen --`:

| Commande | Effet / Effect |
|---|---|
| `update` (ou aucun argument / or no arguments) | Génère et valide un candidat avant de remplacer la copie de travail `generated/`. / Builds and validates a candidate before replacing the working collection. |
| `audit` | Compare les chemins et empreintes de deux régénérations avec `generated/`. Lancez d’abord `update`. / Compares two fresh generations with the existing candidate, file by file. Run update first. |
| `check-sources` | Vérifie les références locales puis la collection dans `generated/`. / Checks local reference integrity and validates the working collection. |
| `generate DEST` | Génère un candidat complet dans un nouveau répertoire dont le parent existe. / Generates a complete candidate in a new directory under an existing parent. |
| `check DEST` | Vérifie un candidat complet situé ailleurs. / Validates a complete candidate at another path. |
| `import-local DEST SNAPSHOTS` | Importe des instantanés déjà disponibles, nommés par clé du registre amont. Vérifie les empreintes et limite chaque fichier à 32 Mio. `DEST` doit être neuf. / Imports local snapshots named by upstream registry key, checking hashes and enforcing a 32 MiB per-file limit. The destination must be new. |
| `monitor-sources BASELINE` | Opération réseau distincte : consulte les en-têtes HTTP des sources surveillées et les compare à une observation antérieure. / Separate network operation checking upstream HTTP headers against a baseline. |
| `compare-headers DIR BASELINE` | Compare hors ligne les en-têtes enregistrés dans `DIR` (un fichier par clé). Crée la baseline si elle manque et signale un changement sans la remplacer. / Compares saved headers offline, initializes a missing baseline, and reports changes without overwriting it. |

Pour essayer la génération dans un répertoire dédié, choisissez un nom de destination encore inexistant / To try generation separately, choose a destination that does not yet exist:

```bash
cargo run --frozen --target "$(rustc -vV | sed -n 's/^host: //p')" -- generate ./candidate-local
cargo run --frozen --target "$(rustc -vV | sed -n 's/^host: //p')" -- check ./candidate-local
```

Pour la branche, `update` alimente trois dossiers voisins, `generated/`, `reports/` et `references/`. Pour la commande isolée `generate DEST` ou `import-local DEST SNAPSHOTS`, le rapport est écrit dans `DEST/reports/review.json` afin que chaque essai reste autonome. La commande `check DEST` recalcule les contrôles en lecture seule. `audit` compare aussi les octets du rapport scientifique aux deux rejeux.

On the branch, update creates the data, report and external-reference directories from source. An isolated generation or import keeps its review under the chosen destination. Checking a candidate is read-only. The audit compares both regenerated scientific reviews with the saved report.

## Publication

Un push sur `datasets` déclenche la génération et l’audit. Pour examiner la publication proposée, Rayan ouvre l’artefact indiqué dans le résumé Actions et lit les deux rapports. Le résumé indique le tag léger d’approbation `dataset-approve-<ID>` et le commit précis auquel l’attacher. Le workflow contrôle l’auteur, la réussite de l’exécution, le SHA du commit et l’empreinte de l’archive. Si la branche a avancé, il faut examiner un nouveau candidat. [Workflow](../.github/workflows/dataset.yml)

A push to `datasets` triggers generation and audit. Rayan reviews the artifact and its reports in the Actions summary. The summary identifies the approval tag and exact audited commit. Publication checks the actor, run result, commit and archive digest; a newer branch head requires a new review.

## Lire un résultat existant avant de compiler / Read an existing result first

Depuis la racine de la branche, sélectionnez une version précise de la collection. Vérifiez son empreinte avant de l’ouvrir dans un tableur, car ce dernier peut modifier sa représentation lors de la sauvegarde. 

From the branch root, select the exact collection version and check the original file before opening it in a program that may rewrite its representation.

```bash
jq '.datasets[] | select(.id == "chemistry-crystal_structure" and .version == "1") |
    {file, size, sha256}' generated/catalogue.json
sha256sum generated/chemistry/crystal_structure/data.csv
jq '.resources[] | {path, integrity}' generated/chemistry/crystal_structure/manifest.json
```

Le catalogue identifie le fichier principal. Le manifeste décrit aussi les annexes : utilisez sa propre empreinte pour chacune. Le lien vers la source scientifique, la place dans le catalogue et l’empreinte du fichier jouent trois rôles différents. Quand vous réutilisez un extrait, conservez la référence de licence au commit d’origine décrite dans le [README](../README.md).

The catalogue locates the primary file. Use the manifest’s separate digest for each auxiliary resource. Scientific attribution, catalogue location and file identity serve different purposes. When reusing an extract, retain the original commit’s license reference as described in the README.

Les instantanés externes figés résident dans `src/reference_inputs/`. La commande `update` recrée leurs copies de publication dans `references/` hors ligne. Les commandes `check-sources` et `audit` comparent aussi les fichiers publiés aux octets embarqués.

Frozen external inputs are bundled with the generator. Update publishes their bytes offline, and both checks verify the published inventory.
