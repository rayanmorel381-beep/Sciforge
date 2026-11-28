<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# Maintenir un champ calculé / Maintaining a computed field

## Suivre une valeur de bout en bout / Trace one value end to end

Dans le profil `maths/linear_system`, le CSV comporte une ligne pour le système entier. Chercher trois composantes numériques dans cette ligne conduit au mauvais fichier. Lisez `solution_resource` dans le [CSV](../generated/maths/linear_system/data.csv), puis ouvrez [solution.json](../generated/maths/linear_system/solution.json) à côté du CSV. Le champ `shape` donne la dimension du vecteur. Le champ `values` contient les trois inconnues calculées.

The primary record identifies a whole system. Follow its resource paths relative to the collection directory. The shape describes the vector. Its values hold the numerical solution. Use the following commands from the datasets checkout to identify what produced those values.

```bash
jq '{shape,values}' generated/maths/linear_system/solution.json
jq '.["/values"] | {domain,operation,format,component,parameters}' \
  generated/asset-lineage/maths/linear_system/solution.json
jq '.["maths/linear_system"] | {required_asset_replays,unbound_numeric_origins}' \
  src/contracts/coverage.json
```

Le premier pointeur, `/values`, désigne la destination dans le fichier publié. Le second, `component: ""`, sélectionne la racine de la sortie du hub. Ici, un seul appel produit un vecteur de trois nombres. Un rejeu déclaré pour la ressource est donc cohérent. Dans les paramètres du solveur, `row_ptr` et `col_idx` représentent la matrice compressée. Dans [la matrice d’entrée](../generated/maths/linear_system/matrix.json), les coordonnées commencent à 1. Le [générateur mathématique](../src/maths.rs) convertit ces indices, vérifie leurs limites et rejette une coordonnée dupliquée avant d’appeler le hub.

The destination pointer and the output component belong to different documents. An empty component selects the entire hub vector. One recorded asset replay covers the three values returned together. The on-disk input uses one-based coordinates. Inspect their conversion to compressed rows if the same coefficients produce a different solution after an importer change.

## Refaire le contrôle et provoquer une erreur / Reproduce the check and exercise a failure

Le problème a été construit avec une solution exacte connue. Pour vérifier chaque équation, on peut multiplier la matrice publiée par la solution et soustraire le second membre. Le contrôle suivant utilise les fichiers locaux et Bash avec jq. La perturbation du deuxième essai existe uniquement en mémoire.

The manufactured system has a known solution. This independent arithmetic check reads the matrix, solution and right-hand side. Its second invocation perturbs one input to the check in memory. Run both invocations in the same shell.

```bash
residual_check() {
  jq -ne --argjson delta "$1" \
    --slurpfile a generated/maths/linear_system/matrix.json \
    --slurpfile b generated/maths/linear_system/rhs.json \
    --slurpfile x generated/maths/linear_system/solution.json '
    ($x[0].values | .[0] += $delta) as $v |
    $a[0] as $m |
    [range(0; $m.shape[0]) as $i |
      (reduce range(0; $m.values|length) as $k (0;
        $m.coordinates[$k] as $c |
        if $c[0]-$m.index_base == $i then
          . + $m.values[$k]*$v[$c[1]-$m.index_base]
        else . end)) - $b[0].values[$i]] as $r |
    {residual:$r,pass:all($r[]; . >= -1e-12 and . <= 1e-12)} |
    ., .pass'
}
residual_check 0
if residual_check 0.01; then echo "Unexpected pass"; else echo "Perturbation detected"; fi
```

Avec les données de cette révision, la solution est voisine de `[1,2,3]`. La première équation vaut `4x₁ − x₂ = 2`. Une hausse de 0,01 sur la première inconnue augmente son résidu de 0,04 et diminue celui de la deuxième équation de 0,01. La troisième équation reste inchangée à l’arrondi près. Ce témoin localise les lignes sensibles à la première colonne. Le [contrôle Rust](../src/reference.rs) vérifie également les trois composantes attendues et le second membre. L’origine de la solution exacte est une fixture du projet. Pour revendiquer une comparaison publique sur un autre système, consignez ses propres entrées et sa référence.

The expected solution is approximately `[1,2,3]`. Perturbing its first component changes the first two residuals by +0.04 and −0.01. The third remains within rounding error. The Rust verifier also checks the expected solution and right-hand side. Cite this as a manufactured exact-solution test. A claim about an external measurement requires a separate reference and matched inputs.

## Ajouter ou modifier un champ / Add or change a field

| Étape / Step | Travail et critère de réception / Change and acceptance criterion |
|---|---|
| 1. Définir la grandeur / Define the quantity | Écrire sa signification, son unité, sa forme et sa provenance. Pour un vecteur, préciser l’ordre des composantes. / Specify meaning, unit, shape, origin and component order. |
| 2. Décrire le support / Choose the representation | Inspecter le [schéma du profil](../schemas/maths/linear_system.schema.json). Ici il décrit des chemins vers des ressources. Pour une nouvelle ressource, documenter son encodage et son chemin dans le manifeste. Vérifier ce qui se passe quand un lecteur ouvre une ancienne collection dépourvue du champ. / Check where the value lives, how it is encoded and how readers handle its absence in older collections. |
| 3. Relier le résultat / Bind the output | Dans le module du domaine, construire l’expérience avec les entrées du cas. Utiliser le parcours existant de [Recorded](../src/lineage.rs) et sélectionner le composant par son pointeur. [execute](../src/generate.rs) appelle le hub via run_reported. Vérifier la forme avant émission. / Reuse the recorded experiment, select the returned component and check its shape before writing. |
| 4. Déclarer la couverture / Declare coverage | Examiner la liaison produite et comparer le chemin de destination et ses paramètres aux attentes de [coverage.json](../src/contracts/coverage.json). Comptabiliser séparément les entrées prescrites. Examiner le diff de la liaison avant d’accepter une nouvelle empreinte. / Review field and asset replay counts, input origins and the actual binding before updating an expected digest. |
| 5. Choisir le témoin / Select evidence | Pour une solution exacte, donner l’équation et un cas qui échoue après une perturbation connue. Pour une série publique, donner table, version, conditions, unités, incertitude et règle de tolérance. / Give the equation and a discriminating failure case, or identify the public table and match measurement conditions and uncertainty. |
| 6. Vérifier le candidat / Review the candidate | Générer dans un dossier neuf avec la [notice](usage.md). Ouvrir le manifeste, la ressource, la liaison et la ligne du profil dans review.json. Expliquer chaque variation de valeur ou de couverture. / Generate into a fresh directory and review the manifest, resource, binding and profile report together. |

## Décider où corriger / Locate the defect

- **La mauvaise matrice arrive au hub.** Comparer chaque couple coordonnée–coefficient du fichier aux indices compressés enregistrés. Une inversion lors de la conversion relève du générateur. / Compare the serialized input with recorded runner parameters to locate a conversion defect.
- **Les paramètres sont corrects, le résultat brut est faux.** Rejouer le même système et conserver le résidu et la révision du moteur. Examiner l’opération appelée via le hub. / Reproduce the residual with identical parameters and investigate the engine operation.
- **La sortie brute est correcte, le fichier est faux.** Vérifier le pointeur de composant, le champ de destination et la sérialisation. / Trace the selected component through binding and emission.
- **Les preuves divergent.** Garder les deux valeurs, leurs conditions et le témoin concordant. Si la cause reste ouverte, conserver cette conclusion dans le rapport. / Preserve both values, conditions and a passing control. Record an unresolved attribution when the evidence is insufficient.
