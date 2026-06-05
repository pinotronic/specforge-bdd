use reqwest::Client;
use serde::{Deserialize, Serialize};

/// Compatible con el endpoint OpenAI de MiniMax:
/// POST https://api.minimax.chat/v1/chat/completions
#[derive(Debug, Clone)]
pub struct MinimaxAssistant {
    api_key: String,
    model: String,
    client: Client,
}

impl MinimaxAssistant {
    pub fn new(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            model: model.into(),
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(90))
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
            messages: Vec<Msg>,
            max_tokens: u32,
        }
        #[derive(Deserialize)]
        struct MsgContent {
            content: Option<String>,
        }
        #[derive(Deserialize)]
        struct Choice {
            message: MsgContent,
        }
        #[derive(Deserialize)]
        struct Response {
            choices: Vec<Choice>,
        }

        let body = Body {
            model: self.model.clone(),
            messages: vec![Msg {
                role: "user",
                content: prompt.to_owned(),
            }],
            max_tokens: 1024,
        };

        let resp = self
            .client
            .post("https://api.minimax.chat/v1/chat/completions")
            .bearer_auth(&self.api_key)
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Error de red con MiniMax: {e}"))?;

        match resp.status().as_u16() {
            401 | 403 => {
                return Err("API key de MiniMax inválida. Verifícala en ⚙ Ajustes IA.".to_owned());
            }
            429 => {
                return Err(
                    "Límite de solicitudes MiniMax alcanzado. Intenta en unos segundos.".to_owned(),
                );
            }
            s if s >= 400 => return Err(format!("Error del servidor MiniMax: {s}")),
            _ => {}
        }

        let parsed: Response = resp
            .json()
            .await
            .map_err(|e| format!("Error al parsear respuesta de MiniMax: {e}"))?;

        parsed
            .choices
            .into_iter()
            .next()
            .and_then(|c| c.message.content)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "Respuesta vacía de MiniMax.".to_owned())
    }
}
