//! Une bibliothèque Rust pour interagir avec l'API de la Fédération Française de Tennis de Table (FFTT), permettant d'accéder aux informations sur les joueurs, clubs, compétitions et classements.
//!
//! # Exemples
//! ## Récupérer un club
//! ```no_run
//! use libfftt::{club::Club, Client};
//!
//! # tokio::runtime::Runtime::new().unwrap().block_on(async {
//! let client = Client::new(libfftt::API).unwrap();
//! let montpellier = Club::new(&client, "11340010").await.unwrap();
//! println!("Nom du club : {}", montpellier.nom);
//! # })
//! ```
//! Affichera :
//! ```text
//! Nom du club : MONTPELLIER TT
//! ```
//!
//! ## Récupérer un joueur
//! ```no_run
//! use libfftt::{joueur::Joueur, Client};
//!
//! # tokio::runtime::Runtime::new().unwrap().block_on(async {
//! let client = Client::new(libfftt::API).unwrap();
//! let felix = Joueur::new(&client, "3421810").await.expect("Erreur lors de la récupération du joueur");
//! println!("Nom du joueur : {}", felix.prenom);
//! # })
//! ```
//! Affichera :
//! ```text
//! Nom du joueur : Felix
//! ```
//!
//! ## Récupérer les joueurs d'un club
//! ```no_run
//! use libfftt::{club::Club, Client};
//!
//! # tokio::runtime::Runtime::new().unwrap().block_on(async {
//! let client = Client::new(libfftt::API).unwrap();
//! let montpellier = Club::new(&client, "11340010").await.unwrap();
//! let joueurs = montpellier.api_joueurs(&client).await.unwrap();
//! # })
//! ```
//! On peut ensuite itérer dessus :
//! ```no_run
//! # use libfftt::{club::Club, Client};
//! # tokio::runtime::Runtime::new().unwrap().block_on(async {
//! # let client = Client::new(libfftt::API).unwrap();
//! # let montpellier = Club::new(&client, "11340010").await.unwrap();
//! # let joueurs = montpellier.api_joueurs(&client).await.unwrap();
//! joueurs.iter().map(|j| println!("Joueur : {} {}, points : {}", j.prenom, j.nom, j.point));
//! # })
//! ```
//!
//! ## Récupérer les équipes d'un club
//! ```no_run
//! use libfftt::{club::Club, Client};
//!
//! # tokio::runtime::Runtime::new().unwrap().block_on(async {
//! let client = Client::new(libfftt::API).unwrap();
//! let montpellier = Club::new(&client, "11340010").await.unwrap();
//! let equipes = montpellier.api_equipes(&client).await.unwrap();
//! # })
//! ```
//! On peut ensuite itérer dessus :
//! ```no_run
//! # use libfftt::{club::Club, Client};
//! # tokio::runtime::Runtime::new().unwrap().block_on(async {
//! # let client = Client::new(libfftt::API).unwrap();
//! # let montpellier = Club::new(&client, "11340010").await.unwrap();
//! # let equipes = montpellier.api_equipes(&client).await.unwrap();
//! equipes.iter().map(|e| println!("Équipe : {}", e.nom));
//! # })
//! ```
//!
/// Client HTTP pour l'API
pub mod client;
/// Club
pub mod club;
/// Objet date permettant les comparaisons
pub mod date;
/// Équipe en compétition
pub mod equipe;
/// Erreurs de la bibliothèque
pub mod error;
/// Joueur
pub mod joueur;
/// Journée de compétition
pub mod journee;
/// Ensemble des rencontres d'une saison
pub mod partie;
/// Poule de l'équipe en compétition
pub mod poule;
/// Tour d'une phase
pub mod tour;

pub use client::Client;
pub use error::FfttError;

/// Base des endpoints d'API
pub const API: &str = "http://fftt.dafunker.com/v1";
/// Mois séparant la phase 1 de la phase 2
pub const MISAISON_MOIS: u8 = 1;
/// Jour du mois séparant la phase 1 de la phase 2
pub const MISAISON_JOUR: u8 = 11;
/// Mois du début de saison
pub const DEBSAISON_MOIS: u8 = 9;
/// Jour du début de saison
pub const DEBSAISON_JOUR: u8 = 1;
