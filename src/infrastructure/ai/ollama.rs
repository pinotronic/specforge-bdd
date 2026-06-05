use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct OllamaAssistant {
    model: String,
    base_url: String,
    client: Client,
}

impl OllamaAssistant {
    pub fn new(model: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            base_url: base_url.into(),
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
                .unwrap_or_default(),
        }
    }

    pub async fn complete(&self, prompt: &str) -> Result<String, String> {
        #[derive(Serialize)]
        struct Body {
            model: String,
            prompt: String,
            stream: bool,
        }
        #[derive(Deserialize)]
        struct Response {
            response: String,
        }

        let url = format!("{}/api/generate", self.base_url);
        let body = Body {
            model: self.model.clone(),
            prompt: prompt.to_owned(),
            stream: false,
        };

        let resp = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_connect() {
                    format!(
                        "No se pudo conectar a Ollama en {}. ¿Está corriendo?",
                        self.base_url
                    )
                } else {
                    format!("Error de red con Ollama: {e}")
                }
            })?;

        if !resp.status().is_success() {
            return Err(format!("Ollama respondió con error: {}", resp.status()));
        }

        let parsed: Response = resp
            .json()
            .await
            .map_err(|e| format!("Error al parsear respuesta de Ollama: {e}"))?;

        Ok(parsed.response)
    }
}
