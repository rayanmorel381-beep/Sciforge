<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# Aide au diagnostic / Troubleshooting

| Symptôme / Symptom | Vérification et suite / Diagnosis and next step |
|---|---|
| Cargo ne trouve pas `sciforge-hub` / missing hub | Depuis le générateur, vérifiez la présence de `../sciforge/crates/hub/Cargo.toml` et le SHA du moteur. / Check the sibling checkout and its revision. |
| Échec de Cargo en mode `--frozen` / frozen build fails | Lisez si Cargo signale un verrou incompatible ou une dépendance absente du cache. Vérifiez le `Cargo.lock` de cette branche et la version de Rust. / Distinguish a lockfile mismatch from a missing cached dependency; check the branch lockfile and toolchain. |
| `audit` échoue après un nettoyage / after cleanup | Vérifiez si `generated/` existe. `update` le reconstruit, puis `audit` peut comparer les deux rejeux. / Rebuild the working candidate with update before auditing. |
| `destination exists` | `generate` et `import-local` exigent un chemin neuf. Pour actualiser la copie de travail standard, utilisez `update`. / Choose a new destination or use update for the standard working collection. |
| `source integrity` ou `snapshot mismatch` | Relevez le chemin ou la clé en erreur, la révision utilisée et son empreinte. Vérifiez le registre pertinent avant de changer la référence. / Identify the failing path or key and compare revision and digest against the appropriate registry. |
| `replay … differs` | Le message nomme le premier chemin divergent. Vérifiez les deux commits, les entrées et la sortie enregistrée du hub. / Use the first differing path to trace the inputs, engine revision and recorded output. |
| Valeur hors tolérance / outside tolerance | Ouvrez les comparaisons du profil dans le rapport. Relevez unité, conditions, écart et témoin concordant éventuel. Une origine indéterminée peut rester ouverte. / Inspect units, conditions, residual and passing evidence. Preserve unresolved findings. |
| Changement de validateur HTTP / upstream headers changed | Comparez l’ancienne et la nouvelle observation, puis examinez le contenu de référence avant d’accepter une nouvelle baseline. Un en-tête inchangé ne prouve pas l’identité du contenu. / Review the source revision before accepting a new baseline; an unchanged header does not establish a content digest. |

Pour un signalement reproductible, joignez le SHA des deux branches, la commande exécutée, le premier message d’erreur et le profil concerné. / Include both commit IDs, the command, first error and affected profile. [Guide de contribution / Contributing](../CONTRIBUTING.md)

### Identifier le premier point de divergence / Locate the first divergence

| Ce que vous observez / Observation | Comment départager les causes / Next discriminating check |
|---|---|
| Le catalogue est lisible, mais une ressource manque. / Catalogue opens, file missing. | Reprenez le chemin de la collection à partir du catalogue et le chemin de la ressource depuis le dossier de son manifeste. Fixez le même SHA pour les deux. / Resolve auxiliary paths relative to their manifest and use the same SHA. |
| La taille correspond, l’empreinte diffère. / Size matches, digest differs. | Comparez les octets d’origine. Une ouverture puis sauvegarde du CSV peut changer les fins de ligne ou les guillemets. / Compare original bytes; a CSV editor can rewrite line endings or quoting. |
| Le rejeu concorde, la référence diverge. / Replay matches, reference differs. | Recherchez la même entrée, les unités et l’axe de référence. Sur la halite, une maille de référence et une maille déduite d’un seul pic ont des incertitudes différentes. / Verify matched inputs, units and reference axes, then inspect measurement assumptions. |
| Le SHA de la source locale change après une mise à jour. / Local source digest changes. | Relevez l’ancien et le nouveau SHA. Comparez la révision de la source, les valeurs transcrites et les sorties touchées avant d’accepter une nouvelle empreinte. / Compare source revision, transcribed inputs and affected outputs before accepting a new pin. |
| L’URL répond, mais le navigateur affiche une vérification humaine. / URL responds with a human-verification page. | Consignez ce résultat séparément. Consultez la notice de l’éditeur ou son identifiant stable. Un HTTP 200 peut aussi désigner la page de vérification. / Record the access limitation and check the publisher record or persistent identifier. |
| La branche a avancé entre audit et publication. / Branch advanced after audit. | Reprenez l’artefact produit pour le nouveau commit, relisez ses écarts et vérifiez son identifiant avant approbation. / Review the artifact produced for the new commit and confirm its ID before approval. |

### Exemple de signalement / Example issue

Pour signaler un changement sur `chemistry/crystal_structure`, indiquez le SHA moteur et générateur, la réflexion `(111)`, l’arête utilisée en ångströms, le résultat actuel et le résultat attendu. Joignez le chemin de la ressource, la comparaison du rapport et la page du tableau expérimental. Notez si la réflexion témoin `(200)` a également changé. Ces informations permettent de reproduire le problème sans publier votre environnement personnel.

For a change affecting the halite comparison, record both commits, the reflection, input cell edge and unit, actual and expected spacing, file and source table. State whether the passing (200) control also changed. This is enough to start a targeted replay without sharing private machine details.
