<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# Exploiter et dépanner le générateur / Operating the generator

## Choisir la bonne opération / Pick the operation

| Besoin / Need | Commande | Effet observable / Observable effect |
|---|---|---|
| Travailler à côté d’une publication existante | `generate DEST` | Crée un candidat complet à un chemin neuf. Un chemin existant provoque un refus. / Creates a candidate under a new path. |
| Examiner ce candidat | `check DEST` | Vérifie cette arborescence et signale les erreurs en lecture seule. / Validates that specific tree. |
| Actualiser l’espace de travail normal | `update` | Utilise `generated/`, `reports/update-report.json` et `reports/benchmark-report.jsonl` dans le projet du générateur. / Updates the standard working candidate and reports. |
| Tester le déterminisme | `audit` | Compare l’inventaire de `generated/` à deux exécutions temporaires. Un dossier manquant, un chemin en plus ou des octets différents sont significatifs. / Compares file paths and contents over two fresh replays. |

## Suivre une mise à jour / Understand an update

1. **Verrou.** `update` prend un verrou de fichier sur `.update.lock`. La présence du nom sur disque ne démontre pas qu’un processus détient encore le verrou. Effacer ce fichier pendant une exécution pourrait permettre à deux processus de travailler sous deux verrous différents.
2. **Construction.** Le candidat et le journal temporaire sont écrits à côté de la collection de travail. Prévoyez de l’espace pour le candidat pendant que la précédente collection est encore présente.
3. **Contrats.** Le programme vérifie le schéma du rapport de benchmark, le nom du format du résultat et le contenu JSON du résultat selon le schéma natif du hub. Une incohérence à ce stade signale un problème de contrat de sérialisation.
4. **Vérification scientifique.** Le contrôle de la collection intervient avant le remplacement du candidat. Le journal de benchmark et le rapport scientifique remplissent des rôles différents : le premier décrit une exécution ; le second rapproche une valeur d’une référence.
5. **Installation.** Si l’inventaire a changé, le programme conserve provisoirement l’ancien `generated/` dans le répertoire temporaire de construction, puis installe le candidat. Au prochain démarrage, la récupération restaure l’ancien répertoire si le répertoire actif manque. Lorsque le répertoire actif existe, le programme nettoie la sauvegarde.
6. **Bilan.** Les rapports sont écrits séparément. Après une interruption, vérifiez la dernière commande terminée avant d’associer un rapport à un candidat. Si nécessaire, relancez `update` puis `audit`.

1. **Lock.** Update acquires a file lock on `.update.lock`. The file can remain after the process exits. Removing it during an update could let another process acquire a different lock.
2. **Build.** The generator stages the candidate and run log on the same filesystem. Allow space for the new tree while the old collection still exists.
3. **Output format.** It checks the benchmark report schema, the result format name and the serialized JSON result against the hub’s native schema.
4. **Scientific review.** Verification precedes installation. The run log records what the engine returned. The review identifies the reference, the comparison conditions and any discrepancy.
5. **Installation and recovery.** When replacing a changed collection, the old tree is held inside the temporary build directory. The next update restores it if `generated/` is missing, or removes the backup if the active tree exists.
6. **Reports.** Reports are written separately. After an interruption, check the last completed command and rerun `update` and `audit` before associating the reports with the candidate.

## Décider à partir du rapport / Act on the summary

```bash
jq '{status, changed_files: ((.changes // []) | length),
     open_profiles: ((.missing_comparable_public_series // {}) | keys),
     retained: ((.retained_differences // []) | length),
     error}' reports/update-report.json
```

| Valeur de `status` | Décision / Decision |
|---|---|
| `generated_and_checked` | Consulter la portée de chaque contrôle si vous comptez tirer une conclusion scientifique. / Check the scope before drawing a scientific conclusion. |
| `generated_with_documented_differences` | Ouvrir les diagnostics conservés. Examiner les valeurs, les unités et les témoins avant d’approuver. / Review retained findings and controls before approval. |
| `generated_with_public_comparison_gaps` | Lire la liste des profils concernés et le motif du manque de comparaison indépendante. / Inspect the named profiles and reasons for the coverage gaps. |
| `failed` | Lire `error` et, s’ils sont présents, les `diagnostics`. Conserver les révisions et le premier contrôle qui échoue. / Inspect the error and any structured diagnostics; record both revisions. |

Une liste `changes` vide indique l’absence de changement dans l’inventaire du candidat. Les durées de benchmark peuvent varier entre deux machines. Pour démontrer le déterminisme des fichiers de la collection, utilisez le résultat de la commande `audit`.

An empty changes list refers to the candidate inventory. Benchmark timings can vary between machines. Use the audit to establish reproducibility of the candidate files. See the [command implementation](../src/command.rs) and [troubleshooting guide](help.md).
