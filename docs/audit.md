<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# Vérifier une collection / Verifying a collection

## Français

**Vérifier un fichier sans compiler.** Au commit à auditer, ouvrez le [catalogue](../generated/catalogue.json). Sélectionnez l’identifiant et la version. Depuis la racine de la branche, exécutez par exemple `sha256sum generated/chemistry/crystal_structure/data.csv` et comparez le résultat au champ `sha256` de cette entrée. Pour une ressource annexe, utilisez le chemin relatif au [manifeste](../generated/chemistry/crystal_structure/manifest.json) et son champ `integrity.sha256`.

**Rejouer le générateur.** Placez le moteur à la révision voulue dans `../sciforge/`. Depuis la racine de la branche `datasets`, les commandes suivantes utilisent le verrou Cargo et les dépendances déjà présentes en cache.

```bash
cargo test --frozen --target "$(rustc -vV | sed -n 's/^host: //p')"
cargo run --frozen --target "$(rustc -vV | sed -n 's/^host: //p')" -- update
cargo run --frozen --target "$(rustc -vV | sed -n 's/^host: //p')" -- audit
```

`update` crée ou actualise `generated/` et écrit les rapports locaux. `audit` compare ce candidat à deux régénérations. Les collections approuvées sont dans `generated/` sur la branche. Pour interpréter un résultat, consultez [review.json](../reports/review.json) et sa portée de contrôle. Un fichier intègre et un calcul reproductible peuvent encore présenter un écart avec une mesure publique. Le README déroule le [cas de la halite](../README.md).

## English

**Verify a file without compiling.** At the commit under review, find the ID and version in the [catalogue](../generated/catalogue.json). From the branch root, run, for example, `sha256sum generated/chemistry/crystal_structure/data.csv` and compare the result with that entry’s `sha256`. For an auxiliary resource, use its path relative to the [manifest](../generated/chemistry/crystal_structure/manifest.json) and its `integrity.sha256`.

**Replay the generator.** Place the intended engine revision at `../sciforge/`. From the `datasets` branch root, run the three commands above with the locked dependencies already in your Cargo cache. `update` creates or refreshes `generated/` and writes local reports. `audit` compares that candidate with two fresh generations. Approved collections live under `generated/` on the branch. Read the scope of the comparison in [review.json](../reports/review.json). A reproducible result can still differ from a public measurement. The [README](../README.md) walks through the halite example.

## Examiner le périmètre d’un contrôle / Inspect the scope of a check

La commande suivante extrait les comparaisons hors tolérance du rapport déjà publié. Elle fonctionne depuis une copie de la branche, sans appeler le moteur. / This reads the existing review from a branch checkout without running the engine.

```bash
jq -r '.[] as $p | $p.comparisons[]? |
  select((.status // "") | startswith("outside tolerance")) |
  [$p.profile, .comparison, .calculated, .published,
   .difference, .absolute_tolerance] | @tsv' reports/review.json
```

Une ligne représente une comparaison. Plusieurs axes, longueurs d’onde ou réflexions peuvent relever d’un même profil. Le signe de `difference` suit ici la convention « calculé moins publié ». Pour interpréter une ligne, gardez l’unité et la tolérance de cette comparaison. Une tolérance absolue en ångströms ne peut pas être appliquée directement à un rapport de transmission sans dimension.

Each line is one comparison. Multiple axes, wavelengths or reflections can belong to the same profile. For these records, the difference is calculated minus published. Interpret it using the unit and absolute tolerance of that comparison.

### Exemple complet / Worked example

```bash
jq '.[] | select(.profile == "chemistry/crystal_structure") |
    .comparisons[]? | select(.diagnosis != null) |
    {inputs, unit, calculated, published, difference,
     absolute_tolerance, diagnosis}' reports/review.json
```

Le résultat contient les indices de Miller, l’arête de la maille, la distance reconstruite et le pic publié. Dans `diagnosis.passing_example`, recherchez la comparaison qui respecte la tolérance. Dans `diagnosis.evidence`, retrouvez la maille que l’on déduit en inversant le calcul du pic. Ce sont deux éléments de preuve distincts. Conservez les deux si vous signalez un changement de comportement.

The result includes Miller indices, cell edge, reconstructed spacing and the published peak. Inspect the passing reflection and the cell edge inferred by inverting the failing reflection. They answer different questions and should both accompany a regression report.

### Lire le bon instantané / Select the right snapshot

Pour une publication, utilisez le catalogue, le manifeste, la ressource et le rapport issus du même SHA. Pour le candidat de travail, lisez `reports/review.json`. Si ces deux rapports divergent, comparez d’abord leurs révisions : un écart apparu dans un candidat ne décrit pas nécessairement l’état déjà publié.

For a publication, read catalogue, manifest, resource and report at the same commit. Use `reports/review.json` for the working candidate. If the reports differ, establish which revisions produced them before interpreting the scientific difference.
