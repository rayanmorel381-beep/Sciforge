<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# Prise en main / Getting started

**Objectif.** Partir d’une copie locale et répondre à trois questions : quelle version est ouverte, les octets sont-ils ceux du catalogue, et le générateur détecte-t-il une altération ? Ce parcours utilise Bash, Git, Cargo, jq et sha256sum. Placez-vous à la racine de la branche `datasets`, à côté de la copie de travail `sciforge`. Gardez le même terminal pendant les étapes.

**Goal.** Use Bash, Git, Cargo, jq and sha256sum. Keep the datasets checkout next to the engine checkout named sciforge. Starting from this layout, identify the revisions, verify one published file and demonstrate that the verifier detects a damaged candidate. Run the commands in order in one Bash session from the datasets checkout. The final exercise uses a disposable directory.

## 1. Identifier les entrées / Identify your inputs

```bash
git branch --show-current
git rev-parse HEAD
git -C ../sciforge rev-parse HEAD
git status --short
git -C ../sciforge status --short
cargo metadata --frozen --no-deps --format-version 1 |
  jq '.packages[] | select(.name == "sciforge-dataset") | {name,version,license_file}'
```

Notez séparément les deux SHA. Si des fichiers de génération ou de calcul ont été modifiés localement, le SHA seul ne permet pas de reproduire votre exécution : conservez également le diff correspondant. La dernière commande doit trouver `sciforge-dataset` et son fichier `LICENSE`. Une erreur sur le manifeste du hub indique qu’il faut vérifier la position du projet voisin avant toute tentative de génération.

Record both revisions. Preserve relevant local changes alongside the SHA if either working tree is dirty. If Cargo cannot resolve the hub manifest, check the sibling checkout before proceeding.

## 2. Vérifier une publication sans compiler / Inspect a release without building

```bash
jq -er '.datasets[] | select(.id=="chemistry-crystal_structure" and .version=="1") |
        [.sha256,("generated/"+.file)] | join("  ")' generated/catalogue.json | sha256sum --check
jq -r '.resources[] | [.id,.path,.encoding.media_type] | @tsv' \
  generated/chemistry/crystal_structure/manifest.json
```

La première commande doit afficher `generated/chemistry/crystal_structure/data.csv: OK`. La seconde donne aussi la ressource annexe `public-replay.json`. Le CSV décrit une maille idéale de type CsCl. C’est dans l’annexe que se trouvent les entrées et résultats des réflexions de la halite. Cette distinction évite d’attribuer une référence de mesure à la mauvaise série.

Expect `generated/chemistry/crystal_structure/data.csv: OK`. Use the manifest to locate the auxiliary replay file. The ideal CsCl model and the public halite comparison are two distinct resources in this collection.

## 3. Tester réellement le refus / Exercise the failure path

Créez une destination temporaire neuve. Les commandes ci-dessous modifient exclusivement le CSV de cette destination. `--frozen` utilise le cache Cargo existant. Le contrôle complet parcourt toutes les collections.

Choose a fresh temporary destination. The commands alter only its CSV. Cargo uses its existing cache in frozen mode. Each full check inspects all collections.

```bash
trial=$(mktemp -d)
cargo run --frozen --target "$(rustc -vV | sed -n 's/^host: //p')" -- generate "$trial/candidate"
cargo run --frozen --target "$(rustc -vV | sed -n 's/^host: //p')" -- check "$trial/candidate"
printf '\n' >> "$trial/candidate/chemistry/crystal_structure/data.csv"
if cargo run --frozen -- check "$trial/candidate" >"$trial/check.log" 2>&1; then
  echo "Unexpected success: inspect the candidate path."
else
  grep -F 'catalogue integrity mismatch' "$trial/check.log"
fi
```

Le premier contrôle doit réussir. Le second doit signaler `catalogue integrity mismatch` pour la collection modifiée. Dans ce message, le chemin désigne le CSV de la collection. Un saut de ligne suffit à changer la taille et l’empreinte. Corriger l’empreinte à la main ferait disparaître un indice utile : conservez le journal, puis régénérez dans une nouvelle destination. Vous pouvez supprimer le dossier temporaire affiché par `echo "$trial"` une fois l’exercice terminé.

The unchanged candidate should pass. Appending a newline should produce a nonzero exit and the specified integrity error. Keep the log if investigating a regression; discard the disposable directory after the exercise. For the standard working candidate and atomic replacement procedure, continue with [the operator guide](maintenance.md).
