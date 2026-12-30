use std::collections::HashMap;

use serde::Deserialize;

use crate::{client::Client, error::FfttError, partie::Partie};

#[derive(Debug, Deserialize, Clone)]
/// Représente un joueur
pub struct Joueur {
    /// numéro de licence
    pub licence: String,
    /// nom du joueur
    pub nom: String,
    /// prénom du joueur
    pub prenom: String,
    // ses points de début de saison
    #[serde(rename = "initm")]
    pub points_init: f32,
    // ses points en début de phase
    pub point: f32,
    // ses points actuels
    #[serde(rename = "virtual")]
    pub r#_virtual: f32,
}

impl Joueur {
    /// créé le joueur en récupérant les données depuis SPID
    /// licence représente le numéro de licence du joueur
    pub async fn new(client: &Client, licence: &str) -> Result<Joueur, FfttError> {
        let j: Joueur = client.get_json(&format!("/joueur/{licence}")).await?;
        log::debug!("Joueur N°{licence}: {}", j.display());
        Ok(j)
    }

    pub fn display(&self) -> String {
        format!("{} {}", self.prenom, self.nom)
    }

    /// récupère les parties du joueur
    pub async fn api_parties(&self, client: &Client) -> Result<Partie, FfttError> {
        let parties: HashMap<String, Vec<Partie>> = client
            .get_json(&format!("/parties/{}", self.licence))
            .await?;
        let list = parties.get("list").ok_or_else(|| {
            FfttError::InvalidResponse("clé 'list' absente de la réponse".to_string())
        })?;
        Ok(Partie::sum_parties(list).regrouper_journees())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[tokio::test]
    async fn test_api_joueur() {
        // Simule une réponse valide.
        let joueur_data = r#"{
            "licence": "12345",
            "nom": "Doe",
            "prenom": "John",
            "initm": 1000.0,
            "point": 1100.0,
            "virtual": 1200.0,
            "parties": {"processed": 0, "num_matchs": 0, "ex": 0, "journees": []},
            "progression": {}
        }"#;

        // Remplacez `reqwest::get` par un mock dans les tests réels.
        let joueur: Joueur = serde_json::from_str(joueur_data).unwrap();
        assert_eq!(joueur.nom, "Doe");
        assert_eq!(joueur.prenom, "John");
        assert_eq!(joueur.points_init, 1000.0);
        assert_eq!(joueur.point, 1100.0);
        assert_eq!(joueur.r#_virtual, 1200.0);
    }

    #[tokio::test]
    async fn test_api_parties() {
        // Simule une réponse pour les parties.
        let partie_data = r#"{
            "list": [
                { "processed": 1, "num_matchs": 2, "ex": 5.0,"journees": [
                    {
                        "epreuve": "FED_Championnat de France par Equipes Masculin",
                        "date": "29/11/2024",
                        "ex": 2.0,
                        "matchs": [
                            {
                                "nom": "DOE John",
                                "coeff": 1.0,
                                "vdf": 0,
                                "ex": 4.0,
                                "licence": "123456",
                                "p": "8"
                            },
                            {
                                "nom": "DHUILE Jean",
                                "coeff": 1.0,
                                "vdf": 1,
                                "ex": -5.0,
                                "licence": "654321",
                                "p": "10"
                            }
                        ]
                    }
                ] },
                { "processed": 0, "num_matchs": 0, "ex": 3.0, "journees": [] }
            ]
        }"#;

        let parties: HashMap<String, Vec<Partie>> = serde_json::from_str(partie_data).unwrap();
        assert!(parties.contains_key("list"));
        assert_eq!(parties["list"].len(), 2);
    }

    #[test]
    fn test_display() {
        let joueur = Joueur {
            licence: "12345".to_string(),
            nom: "Doe".to_string(),
            prenom: "John".to_string(),
            points_init: 1000.0,
            point: 1100.0,
            r#_virtual: 1200.0,
        };
        assert_eq!(joueur.display(), "John Doe");
    }

    #[test]
    fn test_deserialization_champ_manquant() {
        let result: Result<Joueur, _> = serde_json::from_str("{}");
        assert!(result.is_err());
    }
}
