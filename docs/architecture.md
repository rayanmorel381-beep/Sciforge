<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# Architecture et développement / Architecture and development

| Étape / Stage | Responsabilité / Responsibility |
|---|---|
| Entrée / Entry | [main.rs](../src/main.rs) transmet les arguments à [command.rs](../src/command.rs), qui sélectionne la commande, gère le candidat et rédige le bilan. / The entry point delegates argument handling, candidate replacement and update reporting to the command module. |
| Calcul / Calculation | Le module du domaine construit un `Experiment`. Dans [generate.rs](../src/generate.rs), `execute` appelle `sciforge_hub::tools::benchmark::run_reported`, écrit le rapport et retourne le `RunOutput`. / Each domain builds an experiment. The hub returns its output and benchmark report in one call. |
| Provenance | [lineage.rs](../src/lineage.rs) associe un champ à son opération, ses paramètres et son composant de sortie. `Batch` écrit les enregistrements et ressources. / Field bindings identify the operation, inputs and output component needed to replay the value. |
| Validation | [verify.rs](../src/verify.rs) contrôle intégrité, schémas et rejeu. [reference.rs](../src/reference.rs) réalise les comparaisons scientifiques. [diagnostic.rs](../src/diagnostic.rs) conserve les écarts et les témoins comparables. / Verification combines file integrity, schema checks, replay and scientific comparisons; diagnostics retain supporting observations. |

### Modifier une opération / Changing a calculation

Dans [biology.rs](../src/biology.rs), cherchez `dempster-radii.json`. Le générateur fournit à l’opération la distance à l’axe et le rayon central, appelle `Recorded::run`, puis prend la valeur renvoyée avec `field("")`. Dans [reference.rs](../src/reference.rs), cherchez le même nom de fichier : le contrôle relit la valeur sérialisée, la recalcule indépendamment avec `hypot` et la compare au tableau publié. Ces deux étapes répondent à des questions différentes : « avons-nous bien stocké la sortie de SciForge ? » et « cette sortie concorde-t-elle avec la référence ? ».

Search for `dempster-radii.json` in the biology module. Follow the inputs through `Recorded::run` and `field("")` to the stored scalar. Find the same file in the reference module to see the independent calculation and published comparison. A replay checks that the stored result matches the engine output; independent evidence tests the scientific result itself.

Pour ajouter un champ calculé, définissez d’abord son unité et son sens dans le schéma du profil. Dans le module de domaine, liez ce champ à la sortie réelle du hub. Dans le contrôle, indiquez les mêmes entrées et conditions, une référence indépendante et une tolérance justifiée. Vérifiez le contrat dans [coverage.json](../src/contracts/coverage.json). Si la formule de l’opération est en cause, corrigez le moteur puis régénérez. Pour une évolution de référence, inspectez la révision et les valeurs avant de modifier une empreinte.

For a new calculated field, define its meaning and unit in the profile schema, bind the actual hub output, and verify it against independent evidence under the same inputs and conditions. Check the coverage contract. Fix engine formula defects at their source and regenerate. Review changed reference values before changing a pinned digest.

### Lire une liaison réelle / Inspect a real binding

Depuis la racine, ouvrez la liaison du rayon distal de l’avant-bras. La clé est un pointeur dans la ressource annexe. Elle identifie un segment et un axe précis. / From the branch root, inspect the binding for the distal forearm radius. Its key locates a specific segment and axis in the auxiliary resource.

```bash
jq '.["/segments/1/distal"]' generated/asset-lineage/biology/anthropometric_segments/dempster-radii.json
jq '.segments[1]' generated/biology/anthropometric_segments/dempster-radii.json
```

La première commande donne le domaine `Biology`, l’opération `euclidean_distance`, un résultat `Scalar` et deux vecteurs d’entrée. Le pointeur de composant vide désigne la sortie entière. Avec les entrées `[0.303, 0.57]` et `[0, 0]`, on peut retrouver le scalaire de la seconde commande. Pour comparer au tableau anatomique, il faut ensuite retrouver **l’axe distal du même segment** dans le rapport. Comparer au rayon proximal changerait la grandeur testée.

The first command returns a scalar operation and its two input vectors. An empty component pointer selects the whole output. The second command shows the serialized segment. Replay establishes the link between those inputs and that scalar. To test agreement with the anatomical table, select the same segment and distal axis in the review.

### Sortie composite / Composite output

```bash
jq '.["0"]["/inertia_tensor/values/4"]' generated/lineage/biology/anthropometric_segments.json
```

Ici, la clé `0` désigne le premier enregistrement. Le chemin suivant désigne le coefficient du tenseur sérialisé. La liaison indique `slender_segment_properties`, le format `Triple` et le composant `/2`. Lors d’un changement de format de sortie, contrôlez à la fois le pointeur côté hub et le chemin côté profil. Des dimensions compatibles ne suffisent pas à repérer deux coefficients intervertis.

Here the outer key selects the first record, the field path selects the stored tensor element, and component `/2` selects the supplying member of a hub triple. When the output representation changes, check both paths. Matching dimensions alone will not catch swapped components.

### Tester une correction / Testing a change

1. Isolez le premier couple entrée–sortie en échec et reproduisez-le à la révision du rapport. / Isolate the first failing input and output at the reported revision.
2. Exécutez le même calcul avec les unités et conventions du témoin public. Pour une mesure, relevez aussi les conditions expérimentales disponibles. / Match the reference units, conventions and available experimental conditions.
3. Testez un cas concordant de la même série. Si les deux cas évoluent, contrôlez la formule, les unités et le choix de composant avant d’élargir la tolérance. / Test a passing case from the same series and inspect the formula, units and selected component if both change.
4. Après correction, lancez `update` puis `audit`. Comparez les profils affectés dans le bilan de génération et conservez le cas qui distinguait les deux comportements. / Regenerate, replay and review the affected profiles. Keep the discriminating case as a regression control.
