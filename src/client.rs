use std::time::Duration;

use serde::de::DeserializeOwned;

use crate::error::FfttError;

/// Client HTTP pour l'API de la FFTT.
///
/// Encapsule un [`reqwest::Client`] partagé (pool de connexions, timeout,
/// User-Agent) et l'URL de base de l'API. Toutes les requêtes de la bibliothèque
/// passent par ce client, ce qui permet de le configurer (ou de le remplacer
/// par l'URL d'un serveur de test) via [`Client::new`].
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
}

impl Client {
    /// Crée un client interrogeant l'API à l'URL de base donnée,
    /// par exemple [`crate::API`].
    pub fn new(base_url: &str) -> Result<Client, FfttError> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent(concat!("libfftt/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Client {
            http,
            base_url: base_url.trim_end_matches('/').to_string(),
        })
    }

    /// Exécute un GET et retourne le corps de la réponse en texte.
    ///
    /// Une réponse 404 produit [`FfttError::NotFound`], les autres statuts
    /// d'erreur produisent [`FfttError::Http`].
    pub async fn get_text(&self, path: &str) -> Result<String, FfttError> {
        let url = format!("{}{path}", self.base_url);
        let response = self.http.get(&url).send().await?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Err(FfttError::NotFound(url));
        }
        let response = response.error_for_status()?;
        Ok(response.text().await?)
    }

    /// Exécute un GET et désérialise la réponse JSON.
    pub async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, FfttError> {
        let response = self.get_text(path).await?;
        Ok(serde_json::from_str(&response)?)
    }

    /// Exécute un GET et désérialise la réponse XML.
    pub async fn get_xml<T: DeserializeOwned>(&self, path: &str) -> Result<T, FfttError> {
        let response = self.get_text(path).await?;
        Ok(quick_xml::de::from_str(&response)?)
    }
}
