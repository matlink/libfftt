use thiserror::Error;

/// Erreurs possibles lors de l'interrogation de l'API de la FFTT.
#[derive(Debug, Error)]
pub enum FfttError {
    /// Erreur réseau ou de protocole HTTP.
    #[error("erreur HTTP : {0}")]
    Http(#[from] reqwest::Error),
    /// La réponse JSON n'a pas pu être désérialisée.
    #[error("erreur de désérialisation JSON : {0}")]
    Json(#[from] serde_json::Error),
    /// La réponse XML n'a pas pu être désérialisée.
    #[error("erreur de désérialisation XML : {0}")]
    Xml(#[from] quick_xml::de::DeError),
    /// La ressource demandée n'existe pas ou est absente de la réponse.
    #[error("ressource introuvable : {0}")]
    NotFound(String),
    /// La réponse est syntaxiquement valide mais ne contient pas les données attendues.
    #[error("réponse invalide : {0}")]
    InvalidResponse(String),
    /// Une date au format JJ/MM/AAAA est invalide.
    #[error("date invalide : {0}")]
    InvalidDate(String),
}
