use std::mem;

use serde::Deserialize;

use crate::{client::Client, error::FfttError, equipe::Equipe, joueur::Joueur};

#[derive(Debug, Deserialize, Clone)]
/// un club de tennis de table
pub struct Club {
    /// le numéro identifiant le club. Commence généralement par le numéro de département
    pub numero: String,
    /// Le nom du club
    pub nom: String,
    /// Le nom de la salle accueillant les compétitions
    pub nomsalle: String,
    /// L'adresse de la 1ère salle de compétition
    pub adressesalle1: String,
    /// L'adresse de la 2ème salle de compétition
    pub adressesalle2: String,
    /// L'adresse de la 3ème salle de compétition
    pub adressesalle3: String,
    /// Le code postal de la salle
    pub codepsalle: String,
    /// La ville de la salle
    pub villesalle: String,
    /// La latitude de la position GPS de la salle
    pub latitude: String,
    /// La longitude de la position GPS de la salle
    pub longitude: String,
}

impl Club {
    /// Crée le club en interrogeant l'API avec l'id donné
    pub async fn new(client: &Client, idclub: &str) -> Result<Club, FfttError> {
        let doc: DocumentClub = client
            .get_xml(&format!("/proxy/xml_club_detail.php?club={idclub}"))
            .await?;
        let mut club = doc.club.into_iter().next().ok_or_else(|| {
            FfttError::NotFound(format!("club {idclub} absent de la réponse"))
        })?;
        log::debug!("Club trouvé : {}", club.nom);
        // les clubs en France ont une longitude < latitude, on inverse si erreur de saisie par le club
        if let (Ok(latitude), Ok(longitude)) =
            (club.latitude.parse::<f64>(), club.longitude.parse::<f64>())
        {
            if latitude < longitude {
                mem::swap(&mut club.latitude, &mut club.longitude);
            }
        }
        Ok(club)
    }

    /// Retourne l'ensemble des joueurs du club en interrogeant l'API.
    ///
    /// Les joueurs dont la fiche est inexploitable sont ignorés et signalés
    /// dans les logs.
    pub async fn api_joueurs(&self, client: &Client) -> Result<Vec<Joueur>, FfttError> {
        log::info!("Récupération des joueurs du club...");
        let doc: Document = client
            .get_xml(&format!("/proxy/xml_licence_b.php?club={}", self.numero))
            .await?;

        log::info!("Initialisation des joueurs...");
        let mut joueurs = vec![];
        for x in &doc.licence {
            match Joueur::new(client, &x.licence).await {
                Ok(j) => joueurs.push(j),
                Err(e) => log::warn!("Joueur {} ignoré : {}", x.licence, e),
            }
        }
        Ok(joueurs)
    }

    /// Retourne les équipes du club engagées en compétition en interrogeant l'API
    pub async fn api_equipes(&self, client: &Client) -> Result<Vec<Equipe>, FfttError> {
        log::info!("Récupération des équipes du club...");
        let equipes = client
            .get_json(&format!("/club/{}/equipes", self.numero))
            .await?;
        Ok(equipes)
    }
}

#[derive(Debug, Deserialize)]
// représente le document XML retourné par l'API
struct DocumentClub {
    // le club retourné par l'API
    club: Vec<Club>,
}

#[derive(Debug, Deserialize)]
// représente le document XML retourné par l'API
struct Document {
    // l'ensemble des licences des joueurs du club
    licence: Vec<Licence>,
}

#[derive(Debug, Deserialize)]
// un joueur
struct Licence {
    // le numéro de licence
    licence: String,
    // son prénom
    // prenom: String,
}
