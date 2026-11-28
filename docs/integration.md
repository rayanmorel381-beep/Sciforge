<p align="center"><img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"></p>

# Intégrer le lecteur Rust / Using the Rust reader

Une application qui consomme une publication a besoin du lecteur du hub et d’un transport fourni par l’hôte. Elle peut afficher les collections sans compiler le générateur. Le générateur, lui, utilise le hub pour les calculer. Ces deux chemins ont des entrées et des erreurs différentes.

A consuming application uses the hub reader and a host-supplied transport. It can enumerate published collections without building the generator. Generation uses the hub to run calculations; reading uses it to validate published resources.

## Configurer l’hôte / Host setup

Activez la fonctionnalité Cargo `dataset` de `sciforge-hub` dans l’application consommatrice. L’interface de transport est fournie par `sciforge_lib::dataset` avec la fonctionnalité correspondante. L’appel d’initialisation attend une fonction de la signature suivante.

```rust
fn(&str) -> std::io::Result<Option<Box<dyn std::io::Read>>>
```

Enregistrez-la **une fois par processus** avec `install_resource_provider`. Elle renvoie `Ok(Some(stream))` pour une ressource disponible, `Ok(None)` pour une absence confirmée, et `Err(...)` pour un échec du transport. Si votre client utilise un cache local, indexez-le par URL complète incluant le SHA. Une seconde inscription renvoie `AlreadyExists`. Si aucun fournisseur n’a été enregistré, la lecture renvoie `NotConnected`. Une réponse 403 ou une panne réseau signalée comme absence rendrait le diagnostic de l’utilisateur trompeur.

Enable the hub’s `dataset` feature and register a resource provider once at startup. Return a stream, an explicitly absent resource, or a transport error. Cache by full revision-qualified URL. A second registration returns `AlreadyExists`; an unconfigured process reports `NotConnected`.

## Lire une version précise / Read an exact release

Exemple de fonction après installation du transport / Example after installing the transport:

```rust
use sciforge_hub::tools::repository::{Repository, Result};

fn crystal_structure(revision: &str) -> Result<Option<Vec<u8>>> {
    let mut repo = Repository::at_revision(revision)?;
    if repo.available_catalogue()?.is_none() {
        return Ok(None);
    }
    repo.csv("chemistry-crystal_structure", "1").map(Some)
}
```

`at_revision` demande les 40 chiffres hexadécimaux du commit. Pour découvrir la révision courante, `Repository::main_branch()` résout en réalité la **branche datasets** ; `revision()` restitue le SHA choisi. Réutilisez cette instance pour le schéma et les données d’une consultation. `csv` sélectionne le couple identifiant–version et contrôle la taille et l’empreinte SHA‑256 avant de rendre les octets. Le décodage des colonnes appartient ensuite au consommateur.

Use a full 40-digit commit SHA for reproducibility. The historical method name `main_branch()` resolves the **datasets** branch. Keep one instance for the whole read. The reader selects the requested ID and version, then checks the byte length and SHA-256 digest. The consumer decodes the CSV columns.

| Situation | Comportement attendu dans l’application / Suggested application behavior |
|---|---|
| `available_catalogue()` renvoie `Ok(None)` | Afficher « aucune collection disponible ». Un catalogue absent ou valide et vide peut produire cet état. / Render the empty state for a missing or valid empty catalogue. |
| Identifiant connu, version absente | Montrer la version demandée et permettre de revenir au catalogue de la même révision. / Show the requested version and offer navigation back to that revision’s catalogue. |
| Identité ambiguë, schéma invalide, taille ou empreinte incorrecte | Interrompre la lecture de la ressource, relever SHA, identifiant et version. / Stop using the resource and record the revision and collection key. |
| Fournisseur indisponible ou lecture interrompue | Signaler une erreur d’accès et conserver le SHA pour une tentative ultérieure. / Report an access error and keep the revision for a retry. |

## Tester l’intégration hors ligne / Offline integration test

```bash
cargo test --frozen --target "$(rustc -vV | sed -n 's/^host: //p')" --manifest-path ../sciforge/Cargo.toml \
  -p sciforge-hub --lib --no-default-features --features dataset tools::repository::
```

Les tests existants injectent un fournisseur local, résolvent un fragment de schéma sur une révision figée, vérifient l’état « catalogue absent » et rejettent une version ambiguë ou un contenu altéré. Ce parcours teste le contrat du lecteur indépendamment de la disponibilité de GitHub.

These tests exercise the provider contract, pinned schema resolution, missing catalogue handling, duplicate versions and content verification without depending on a live publication.
