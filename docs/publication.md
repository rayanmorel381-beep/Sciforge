<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# Examiner et publier une révision / Reviewing a release

Ce parcours concerne le mainteneur qui doit décider si un artefact précis peut devenir la version publique. Pour la génération locale, voir la [notice](usage.md). Pour les conditions de réutilisation du résultat, voir la [licence](../LICENSE).

This procedure is for reviewing a specific candidate artifact. The workflow is defined on the [datasets branch](../.github/workflows/dataset.yml).

Le job de génération supprime les sorties du checkout du runner, puis lance `sciforge-dataset update` et `audit`. La collection proposée provient de cette exécution. Une génération locale sert à vérifier le code. Pour publier, approuvez l’artefact GitHub associé au commit du générateur. Le job de publication extrait son dossier `generated/` tel quel après vérification de l’empreinte de l’archive.

The generation job clears the runner checkout’s outputs, then runs `sciforge-dataset update` and `audit`. Local runs are for testing. Approve the GitHub artifact for the generator commit to publish the exact `generated/` tree from that run after the archive digest is verified.

## 1. Associer les deux révisions / Identify both revisions

Le workflow ouvre la branche `main` pour le moteur et le commit déclencheur de `datasets` pour le générateur. Dans l’archive candidate, `engine-revision.txt` identifie le moteur et `generator-revision.txt` le générateur. Un nom de branche ou la version Cargo ne suffit pas à retrouver exactement le code exécuté. Gardez également l’identifiant numérique de l’artefact et celui de l’exécution Actions.

Read both revision files in the candidate archive. Keep the artifact ID and run ID alongside the two SHAs. They distinguish a particular artifact from another build of the same source.

## 2. Examiner l’archive localement / Read an existing archive

Avec une archive déjà présente sur disque, ces commandes lisent les entrées sans les extraire par-dessus votre branche. Indiquez le chemin de votre archive dans la variable `archive`.

Set `archive` to the path of the candidate ZIP already on disk. These commands read entries without extracting anything into the checkout.

```bash
archive=/chemin/vers/candidat.zip
unzip -p "$archive" engine-revision.txt
unzip -p "$archive" generator-revision.txt
unzip -p "$archive" reports/update-report.json | jq '{status, changes, retained_differences}'
unzip -p "$archive" generated/catalogue.json | jq '.datasets | length'
```

Examinez en priorité les changements d’unité, de source, de schéma ou de liaison au hub. Pour un écart conservé, ouvrez le contrôle concordant et le contre-exemple. Un changement du total de collections peut venir d’une nouvelle collection d’un profil existant : comparez les couples identifiant–version avant de conclure à l’ajout d’un domaine.

Inspect changes to units, source revision, schema and output bindings first. For a retained discrepancy, review both the failing comparison and the available passing control. Compare collection keys to understand a change in collection count.

## 3. Conditions d’approbation / Approval conditions

Rayan approuve avec un tag léger de forme `dataset-approve-<identifiant numérique de l’artefact>` sur le commit audité. Le workflow vérifie que l’acteur et l’acteur déclencheur sont le propriétaire du dépôt, que l’artefact provient d’une exécution réussie du workflow sur `datasets`, que son nom correspond à la tentative et que l’archive correspond à l’empreinte fournie par GitHub. Avant la publication, il compare le SHA enregistré dans l’artefact à la tête de la branche.

Rayan approves the audited commit with a lightweight tag named `dataset-approve-<numeric artifact ID>`. The workflow checks both actor identities against the repository owner, verifies the successful datasets workflow run and attempt, confirms the archive digest supplied by GitHub and compares the recorded generator SHA with the current branch head.

Si la branche a avancé ou si l’artefact a expiré, examinez un nouveau candidat. Si l’empreinte diffère, écartez l’archive et relevez les identifiants de l’exécution et de l’artefact.

If the branch advanced, review a candidate for the new head. If an artifact expired, generate and review a fresh one. If the digest check fails, stop using that archive and record the run and artifact IDs. Reusing an old approval would not demonstrate that the newly built bytes were reviewed.

## 4. Retrouver la publication / Verify the published state

Après publication, relevez le commit créé sur `datasets`. Les collections et le catalogue se trouvent dans `generated/`. Le workflow conserve `engine-revision.txt` et utilise `generator-revision.txt` comme contrôle préalable sans l’extraire dans la publication. Le message du commit indique le SHA du générateur audité et l’identifiant de l’artefact lorsque le workflow crée un commit. Si le contenu est identique, le workflow peut finir sans créer de commit.

After publication, pin the resulting datasets commit for readers. Use the catalogue under `generated/` and per-resource digests for that revision. For the origin of a workflow-created release, inspect the engine revision file and the publishing commit message. Catalogue entries are relative to the published `generated/` directory.
