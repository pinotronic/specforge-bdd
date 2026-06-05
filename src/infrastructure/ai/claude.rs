use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct ClaudeAssistant {
    api_key: String,
    model: String,
    client: Client,
}

impl ClaudeAssistant {
    pub fn new(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            model: model.into(),
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(60))
                .build()
                .unwrap_or_default(),
        }
    }

    pub async fn complete(&self, prompt: &str) -> Result<String, String> {
        #[derive(Serialize)]
        struct Msg {
            role: &'static str,
            content: String,
        }
        #[derive(Serialize)]
        struct Body {
            model: String,
            max_tokens: u32,
            messages: Vec<Msg>,
        }
        #[derive(Deserialize)]
        struct Block {
            text: Option<String>,
        }
        #[derive(Deserialize)]
        struct Response {
            content: Vec<Block>,
        }

        let body = Body {
            model: self.model.clone(),
            max_tokens: 1024,
            messages: vec![Msg {
                role: "user",
                content: prompt.to_owned(),
            }],
        };

        let resp = self
            .client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Error de red: {e}"))?;

        match resp.status().as_u16() {
            401 => return Err("API key inválida. Verifícala en ⚙ Ajustes IA.".to_owned()),
            429 => {
                return Err("Límite de solicitudes alcanzado. Intenta en unos segundos.".to_owned());
            }
            s if s >= 400 => return Err(format!("Error del servidor Claude: {s}")),
            _ => {}
        }

        let parsed: Response = resp
            .json()
            .await
            .map_err(|e| format!("Error al parsear respuesta: {e}"))?;

        parsed
            .content
            .into_iter()
            .find_map(|b| b.text)
            .ok_or_else(|| "Respuesta vacía de Claude.".to_owned())
    }
}
