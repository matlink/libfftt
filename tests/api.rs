mod common;

use common::{MockServer, Route};
use libfftt::club::Club;
use libfftt::joueur::Joueur;
use libfftt::{Client, FfttError};

fn club_xml(latitude: &str, longitude: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<response>
  <club>
    <numero>11340010</numero>
    <nom>MONTPELLIER TT</nom>
    <nomsalle>Salle des sports</nomsalle>
    <adressesalle1>1 rue de la Paillade</adressesalle1>
    <adressesalle2>2 avenue de Lodève</adressesalle2>
    <adressesalle3>3 rue de l'Avenir</adressesalle3>
    <codepsalle>34000</codepsalle>
    <villesalle>Montpellier</villesalle>
    <latitude>{latitude}</latitude>
    <longitude>{longitude}</longitude>
  </club>
</response>"#
    )
}

fn joueur_json(licence: &str) -> String {
    format!(
        r#"{{
            "licence": "{licence}",
            "nom": "LEBRUN",
            "prenom": "Felix",
            "initm": 1000.0,
            "point": 1100.0,
            "virtual": 1200.0
        }}"#
    )
}

#[tokio::test]
async fn test_club() {
    let server = MockServer::start(vec![Route::new(
        "/proxy/xml_club_detail.php?club=11340010",
        &club_xml("43.6108", "3.8767"),
    )])
    .await;
    let client = Client::new(&server.base_url).unwrap();

    let club = Club::new(&client, "11340010").await.unwrap();
    assert_eq!(club.nom, "MONTPELLIER TT");
    assert_eq!(club.numero, "11340010");
    assert_eq!(club.latitude, "43.6108");
    assert_eq!(club.longitude, "3.8767");
}

#[tokio::test]
async fn test_club_coordonnees_inversees() {
    // La comparaison doit être numérique : "9.9" < "10.1" numériquement,
    // alors que lexicographiquement "9.9" > "10.1".
    let server = MockServer::start(vec![Route::new(
        "/proxy/xml_club_detail.php?club=11340010",
        &club_xml("9.9", "10.1"),
    )])
    .await;
    let client = Client::new(&server.base_url).unwrap();

    let club = Club::new(&client, "11340010").await.unwrap();
    assert_eq!(club.latitude, "10.1");
    assert_eq!(club.longitude, "9.9");
}

#[tokio::test]
async fn test_club_introuvable() {
    let server = MockServer::start(vec![Route::with_status(
        "/proxy/xml_club_detail.php?club=00000000",
        404,
        "not found",
    )])
    .await;
    let client = Client::new(&server.base_url).unwrap();

    let result = Club::new(&client, "00000000").await;
    assert!(matches!(result, Err(FfttError::NotFound(_))));
}

#[tokio::test]
async fn test_joueur() {
    let server = MockServer::start(vec![Route::new(
        "/joueur/3421810",
        &joueur_json("3421810"),
    )])
    .await;
    let client = Client::new(&server.base_url).unwrap();

    let joueur = Joueur::new(&client, "3421810").await.unwrap();
    assert_eq!(joueur.nom, "LEBRUN");
    assert_eq!(joueur.prenom, "Felix");
    assert_eq!(joueur.licence, "3421810");
}

#[tokio::test]
async fn test_joueur_reponse_invalide() {
    // Une réponse 200 dont le corps ne correspond pas au modèle produit
    // une erreur, pas une panique.
    let server = MockServer::start(vec![Route::new("/joueur/12345", "{}")]).await;
    let client = Client::new(&server.base_url).unwrap();

    let result = Joueur::new(&client, "12345").await;
    assert!(matches!(result, Err(FfttError::Json(_))));
}

#[tokio::test]
async fn test_club_joueurs() {
    let server = MockServer::start(vec![
        Route::new(
            "/proxy/xml_licence_b.php?club=11340010",
            r#"<?xml version="1.0" encoding="UTF-8"?>
<response>
  <licence><licence>3421810</licence></licence>
  <licence><licence>9999999</licence></licence>
</response>"#,
        ),
        Route::new("/joueur/3421810", &joueur_json("3421810")),
        Route::with_status("/joueur/9999999", 404, "not found"),
    ])
    .await;
    let client = Client::new(&server.base_url).unwrap();

    let club = Club {
        numero: "11340010".to_string(),
        nom: "MONTPELLIER TT".to_string(),
        nomsalle: String::new(),
        adressesalle1: String::new(),
        adressesalle2: String::new(),
        adressesalle3: String::new(),
        codepsalle: String::new(),
        villesalle: String::new(),
        latitude: String::new(),
        longitude: String::new(),
    };
    let joueurs = club.api_joueurs(&client).await.unwrap();
    // Le joueur en 404 est ignoré sans faire échouer l'appel.
    assert_eq!(joueurs.len(), 1);
    assert_eq!(joueurs[0].nom, "LEBRUN");
}

#[tokio::test]
async fn test_club_equipes() {
    let server = MockServer::start(vec![Route::new(
        "/club/11340010/equipes",
        r#"[
            {
                "idequipe": "123456",
                "libequipe": "MONTPELLIER TT 1",
                "libepr": "Championnat de France par Equipes",
                "libdivision": "Nationale 1",
                "liendivision": "D1=Occitanie&cx_poule=2"
            }
        ]"#,
    )])
    .await;
    let client = Client::new(&server.base_url).unwrap();

    let club = Club {
        numero: "11340010".to_string(),
        nom: String::new(),
        nomsalle: String::new(),
        adressesalle1: String::new(),
        adressesalle2: String::new(),
        adressesalle3: String::new(),
        codepsalle: String::new(),
        villesalle: String::new(),
        latitude: String::new(),
        longitude: String::new(),
    };
    let equipes = club.api_equipes(&client).await.unwrap();
    assert_eq!(equipes.len(), 1);
    assert_eq!(equipes[0].nom, "MONTPELLIER TT 1");
    assert_eq!(equipes[0].poule.division, "Occitanie");
    assert_eq!(equipes[0].poule.numero, "2");
}

#[tokio::test]
async fn test_joueur_parties() {
    let server = MockServer::start(vec![Route::new(
        "/parties/3421810",
        r#"{
            "list": [
                {
                    "processed": 1,
                    "num_matchs": 2,
                    "ex": 5.0,
                    "journees": [
                        {
                            "date": "29/11/2024",
                            "ex": 2.0,
                            "matchs": [
                                {"nom": "DOE John", "coeff": 1.0, "ex": 4.0},
                                {"nom": "DHUILE Jean", "coeff": 1.0, "ex": -5.0}
                            ]
                        },
                        {
                            "date": "29/11/2024",
                            "ex": 1.0,
                            "matchs": [
                                {"nom": "MARTIN Paul", "coeff": 1.0, "ex": 1.0}
                            ]
                        }
                    ]
                }
            ]
        }"#,
    )])
    .await;
    let client = Client::new(&server.base_url).unwrap();

    let joueur = Joueur {
        licence: "3421810".to_string(),
        nom: "LEBRUN".to_string(),
        prenom: "Felix".to_string(),
        points_init: 1000.0,
        point: 1100.0,
        r#_virtual: 1200.0,
    };
    let parties = joueur.api_parties(&client).await.unwrap();
    // Les deux journées à la même date sont regroupées.
    assert_eq!(parties.journees.len(), 1);
    assert_eq!(parties.journees[0].ex(), 0.0);
}
