# libfftt : Bibliothèque Rust d'interrogation des API de la Fédération Française de Tennis de Table
libfftt est une biblothèque Rust permettant d'interroger les API de la fédération française de tennis de table.
Elle permet notamment de récupérer :
  * les clubs (nom, adresse, ...)
  * les joueurs (nom, prénom, points, ...)
  * les équipes engagées en compétition
  * les rencontres effectuées

## Utilisation

Toutes les requêtes passent par un `Client` partagé (timeout, pool de connexions), et les
méthodes qui interrogent l'API retournent un `Result<_, FfttError>` :

```rust
use libfftt::{club::Club, Client};

#[tokio::main]
async fn main() -> Result<(), libfftt::FfttError> {
    let client = Client::new(libfftt::API)?;
    let club = Club::new(&client, "11340010").await?;
    println!("Club : {}", club.nom);

    let joueurs = club.api_joueurs(&client).await?;
    for joueur in joueurs {
        println!("Joueur : {} {}", joueur.prenom, joueur.nom);
    }
    Ok(())
}
```

L'URL de base de l'API est configurable via `Client::new`, ce qui permet notamment de la
remplacer par un serveur de test.
